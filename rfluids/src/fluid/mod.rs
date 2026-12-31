//! Thermophysical properties of substances.
//!
//! This module provides a comprehensive interface for calculating thermodynamic
//! and transport properties of various substances, including pure fluids and different mixtures
//! (i.e., [`Substance`] or any of its subsets).
//!
//! # Types
//!
//! The core type for managing thermophysical properties of substances is [`Fluid`].
//! It encompasses various state management features and property calculations.
//! The [`Fluid`] struct is generic over the state variant ([`Defined`] or [`Undefined`]).
//! Depending on the state variant, the [`Fluid`] instance has different functionality
//! (e.g., with [`Undefined`] state variant it has only trivial properties available,
//! but with [`Defined`] state variant it supports a full set of property calculations).
//! The [`Fluid`] struct can be created from any [`Pure`], [`IncompPure`], or [`BinaryMix`] using
//! the [`From`]/[`Into`] traits; and from any [`PredefinedMix`], [`CustomMix`], [`Substance`], or
//! [`SubstanceWithBackend`] using the [`TryFrom`]/[`TryInto`] traits. This is due to the fact
//! that predefined and custom mixtures, or custom backend combinations, can potentially be
//! unsupported by `CoolProp`.
//! For advanced control over backend selection, use [`Fluid::builder`].

pub mod backend;
mod common;
mod defined;
mod invariant;
mod request;
mod undefined;

use std::{fmt::Debug, marker::PhantomData, sync::Mutex};

use backend::Backend;
use request::FluidUpdateRequest;

use crate::{
    cache::DenseOutputCache,
    io::{FluidParam, FluidTrivialParam, Phase},
    native::{AbstractState, CoolPropError},
    state_variant::{Defined, StateVariant, Undefined},
    substance::{
        BinaryMix, CustomMix, IncompPure, PredefinedMix, Pure, Substance, SubstanceWithBackend,
    },
};

/// Result type for operations that could fail while updating fluid state.
pub type StateResult<T> = Result<T, FluidStateError>;

/// Result type for operations that could fail while retrieving fluid properties.
pub type OutputResult<T> = Result<T, FluidOutputError>;

/// Provider of thermophysical properties of substances.
///
/// It implements the [Typestate Pattern](https://en.wikipedia.org/wiki/Typestate_analysis)
/// and has one generic type parameter: `S` -- state variant _([`Defined`] or [`Undefined`])_.
///
/// Depending on `S`, the `Fluid` instance has different functionality
/// (e.g., with [`Undefined`] state variant it has only trivial properties available,
/// but with [`Defined`] state variant it supports a full set of property calculations).
///
/// # Thread Safety
///
/// [`Fluid`] implements [`Send`] and [`Sync`], so shared references (`&Fluid`) can be accessed
/// concurrently across threads. Cached property reads proceed in parallel, while uncached
/// calculations on a single instance are serialized through its underlying [`AbstractState`].
/// For compute-heavy parallel workloads, prefer creating a separate [`Fluid`] instance per
/// thread.
///
/// # Equality
///
/// [`PartialEq`] compares configuration and normalized, order-independent state-defining inputs
/// rather than evaluating and comparing thermodynamic properties:
///
/// - For `Fluid<Undefined>`, equality compares [`backend`](Self::backend),
///   [`substance`](Self::substance), and [`specified_phase`](Self::specified_phase).
/// - For `Fluid<Defined>`, equality additionally compares the canonical input pair, exact input
///   values, and the phase hint active when the current state was computed.
///
/// Input order does not matter (`(P, T)` equals `(T, P)`), and cached outputs do not affect
/// equality. However, physically equivalent states defined by different input pairs (such as
/// `(P, T)` vs. `(P, H)`), different backends, different [`CustomMix`] fraction bases, or
/// different [`specified_phase`](Self::specified_phase) hints are not considered equal.
///
/// # See Also
///
/// - [Fluid Properties](https://coolprop.org/fluid_properties/index.html)
#[derive(Debug)]
pub struct Fluid<S: StateVariant = Defined> {
    backend: Mutex<AbstractState>,
    backend_variant: Backend,
    substance: Substance,
    specified_phase: Phase,
    update_request: Option<FluidUpdateRequest>,
    outputs: DenseOutputCache<FluidParam, FluidOutputError>,
    trivial_outputs: DenseOutputCache<FluidTrivialParam, FluidOutputError>,
    state: PhantomData<S>,
}

impl TryFrom<Substance> for Fluid<Undefined> {
    type Error = FluidBuildError;

    /// Creates and returns a new [`Fluid`] instance
    /// with [`Undefined`] state variant from any [`Substance`].
    ///
    /// If you need advanced control over backend selection, consider using [`Fluid::builder`].
    ///
    /// # Errors
    ///
    /// Returns a [`FluidBuildError`] for unsupported custom mixtures.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water = Substance::from(Pure::Water);
    /// assert!(Fluid::try_from(water).is_ok());
    ///
    /// let supported_mix =
    ///     Substance::from(CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)])?);
    /// assert!(Fluid::try_from(supported_mix).is_ok());
    ///
    /// let unsupported_mix =
    ///     Substance::from(CustomMix::mass_based([(Pure::Orthohydrogen, 0.6), (Pure::R32, 0.4)])?);
    /// assert!(Fluid::try_from(unsupported_mix).is_err());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    fn try_from(value: Substance) -> Result<Self, Self::Error> {
        Self::builder().substance(value).build()
    }
}

impl From<Pure> for Fluid<Undefined> {
    /// Creates and returns a new [`Fluid`] instance with [`Undefined`] state variant
    /// from [`Pure`].
    ///
    /// If you need advanced control over backend selection, consider using [`Fluid::builder`].
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water = Fluid::from(Pure::Water);
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    fn from(value: Pure) -> Self {
        Substance::from(value).try_into().unwrap()
    }
}

impl From<IncompPure> for Fluid<Undefined> {
    /// Creates and returns a new [`Fluid`] instance with [`Undefined`] state variant
    /// from [`IncompPure`].
    ///
    /// If you need advanced control over backend selection, consider using [`Fluid::builder`].
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let incomp_water = Fluid::from(IncompPure::Water);
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    fn from(value: IncompPure) -> Self {
        Substance::from(value).try_into().unwrap()
    }
}

impl From<BinaryMix> for Fluid<Undefined> {
    /// Creates and returns a new [`Fluid`] instance with [`Undefined`] state variant
    /// from [`BinaryMix`].
    ///
    /// If you need advanced control over backend selection, consider using [`Fluid::builder`].
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let propylene_glycol = Fluid::from(BinaryMixKind::MPG.with_fraction(0.4)?);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    fn from(value: BinaryMix) -> Self {
        Substance::from(value).try_into().unwrap()
    }
}

impl TryFrom<PredefinedMix> for Fluid<Undefined> {
    type Error = FluidBuildError;

    /// Tries to create and return a new [`Fluid`] instance with [`Undefined`] state variant
    /// from [`PredefinedMix`].
    ///
    /// If you need advanced control over backend selection, consider using [`Fluid::builder`].
    ///
    /// # Errors
    ///
    /// Returns a [`FluidBuildError`] for unsupported predefined mixtures.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// assert!(Fluid::try_from(PredefinedMix::R444A).is_ok());
    /// assert!(Fluid::try_from(PredefinedMix::R401A).is_err());
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    fn try_from(value: PredefinedMix) -> Result<Self, Self::Error> {
        Substance::from(value).try_into()
    }
}

impl TryFrom<CustomMix> for Fluid<Undefined> {
    type Error = FluidBuildError;

    /// Tries to create and return a new [`Fluid`] instance with [`Undefined`] state variant
    /// from [`CustomMix`].
    ///
    /// If you need advanced control over backend selection, consider using [`Fluid::builder`].
    ///
    /// # Errors
    ///
    /// Returns a [`FluidBuildError`] for unsupported custom mixtures.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let supported_mix = CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)])?;
    /// assert!(Fluid::try_from(supported_mix).is_ok());
    ///
    /// let unsupported_mix = CustomMix::mass_based([(Pure::Orthohydrogen, 0.6), (Pure::R32, 0.4)])?;
    /// assert!(Fluid::try_from(unsupported_mix).is_err());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    fn try_from(value: CustomMix) -> Result<Self, Self::Error> {
        Substance::from(value).try_into()
    }
}

impl TryFrom<SubstanceWithBackend> for Fluid<Undefined> {
    type Error = FluidBuildError;

    /// Tries to create and return a new [`Fluid`] instance with [`Undefined`] state variant
    /// from [`SubstanceWithBackend`].
    ///
    /// # Errors
    ///
    /// Returns a [`FluidBuildError`] for invalid backends or unsupported mixtures.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let if97_water = Substance::from(Pure::Water).into_with_backend(BaseBackend::If97);
    /// let fluid = Fluid::try_from(if97_water)?;
    /// assert_eq!(fluid.backend(), BaseBackend::If97.into());
    ///
    /// let invalid = Substance::from(Pure::R32).into_with_backend(BaseBackend::If97);
    /// assert!(Fluid::try_from(invalid).is_err());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::builder`]
    /// - [`SubstanceWithBackend`]
    fn try_from(value: SubstanceWithBackend) -> Result<Self, Self::Error> {
        Self::builder().substance(value.substance).backend(value.backend).build()
    }
}

/// Error during building of the [`Fluid`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FluidBuildError {
    /// Failed to build the fluid.
    #[error("unable to build fluid: {0}")]
    BuildFailed(#[from] CoolPropError),
}

/// Error during specifying the phase for a [`Fluid`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FluidPhaseError {
    /// Failed to specify the phase.
    #[error("failed to specify the fluid phase: {0}")]
    SpecifyFailed(#[from] CoolPropError),
}

/// Error during [`Fluid::update`] or [`Fluid::in_state`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FluidStateError {
    /// Specified inputs are invalid.
    #[error("specified inputs (`{0:?}`, `{1:?}`) are invalid")]
    InvalidInputPair(FluidParam, FluidParam),

    /// Some of the specified input value is infinite or NaN.
    #[error("input values must be finite")]
    InvalidInputValue,

    /// Failed to update the fluid state due to unsupported inputs or invalid state.
    #[error("failed to update the fluid state: {0}")]
    UpdateFailed(#[from] CoolPropError),
}

/// Error during [`Fluid::update_with_output`] or [`Fluid::update_with_outputs`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FluidUpdateOutputError {
    /// Failed to update the fluid state.
    #[error(transparent)]
    State(#[from] FluidStateError),

    /// Failed to calculate the output parameter value.
    #[error(transparent)]
    Output(#[from] FluidOutputError),
}

/// Error during calculation of the [`Fluid`] output parameter value.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FluidOutputError {
    /// Specified trivial output parameter is not available.
    #[error("specified trivial output parameter `{0:?}` is not available")]
    UnavailableTrivialOutput(FluidTrivialParam),

    /// Specified output parameter is not available.
    #[error("specified output parameter `{0:?}` is not available")]
    UnavailableOutput(FluidParam),

    /// Failed to calculate the output parameter value.
    #[error("failed to calculate the output value of `{0:?}`: {1}")]
    CalculationFailed(FluidParam, #[source] CoolPropError),
}

#[cfg(test)]
mod tests {
    use static_assertions::assert_impl_all;
    use strum::IntoEnumIterator;

    use super::*;
    use crate::{fluid::backend::BaseBackend, substance::*};

    assert_impl_all!(Fluid<Undefined>: Send, Sync);
    assert_impl_all!(Fluid: Send, Sync);

    #[test]
    fn from_each_pure() {
        for substance in Pure::iter() {
            // Given
            let sut = Fluid::from(substance);

            // When
            let res = size_of_val(&sut);

            // Then
            assert!(res > 0);
        }
    }

    #[test]
    fn from_each_incomp_pure() {
        for substance in IncompPure::iter() {
            // Given
            let sut = Fluid::from(substance);

            // When
            let res = size_of_val(&sut);

            // Then
            assert!(res > 0);
        }
    }

    #[test]
    fn from_each_binary_mix() {
        for kind in BinaryMixKind::iter() {
            // Given
            let sut = Fluid::from(
                kind.with_fraction(kind.min_fraction().midpoint(kind.max_fraction())).unwrap(),
            );

            // When
            let res = size_of_val(&sut);

            // Then
            assert!(res > 0);
        }
    }

    #[test]
    fn try_from_supported_predefined_mix() {
        // Given
        let supported_mix = PredefinedMix::R444A;

        // When
        let res = Fluid::try_from(supported_mix);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn try_from_unsupported_predefined_mix() {
        // Given
        let unsupported_mix = PredefinedMix::R401A;

        // When
        let res = Fluid::try_from(unsupported_mix);

        // Then
        assert!(res.is_err());
    }

    #[test]
    fn try_from_supported_custom_mix() {
        // Given
        let supported_mix = CustomMix::mass_based([(Pure::R32, 0.7), (Pure::R134a, 0.3)]).unwrap();

        // When
        let res = Fluid::try_from(supported_mix);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn try_from_unsupported_custom_mix() {
        // Given
        let unsupported_mix =
            CustomMix::mole_based([(Pure::Xenon, 0.1), (Pure::R22, 0.9)]).unwrap();

        // When
        let res = Fluid::try_from(unsupported_mix);

        // Then
        assert!(res.is_err());
    }

    #[test]
    fn try_from_substance_with_backend() {
        // Given
        let value = Substance::from(Pure::Water).into_with_backend(BaseBackend::If97);

        // When
        let sut = Fluid::try_from(value).unwrap();

        // Then
        assert_eq!(sut.substance(), &Substance::from(Pure::Water));
        assert_eq!(sut.backend(), BaseBackend::If97.into());
    }

    #[test]
    fn try_from_substance_with_invalid_backend() {
        // Given
        let value = Substance::from(Pure::R32).into_with_backend(BaseBackend::If97);

        // When
        let res = Fluid::try_from(value);

        // Then
        assert!(res.is_err());
    }
}
