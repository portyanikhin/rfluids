//! Thermophysical properties of _**real**_ humid air.
//!
//! This module provides a comprehensive interface for calculating thermophysical properties of
//! _**real**_ humid air through the [`HumidAir`] struct.
//!
//! Properties are calculated in accordance with **ASHRAE RP-1485**.

mod common;
mod defined;
mod invariant;
mod request;
mod undefined;

use std::marker::PhantomData;

use request::HumidAirUpdateRequest;

use crate::{
    cache::DenseOutputCache,
    io::HumidAirParam,
    native::CoolPropError,
    state_variant::{Defined, StateVariant},
};

/// Result type for operations that could fail while updating humid air state.
pub type StateResult<T> = Result<T, HumidAirStateError>;

/// Result type for operations that could fail while retrieving humid air properties.
pub type OutputResult<T> = Result<T, HumidAirOutputError>;

/// Provider of thermophysical properties of _**real**_ humid air.
///
/// It implements the [Typestate Pattern](https://en.wikipedia.org/wiki/Typestate_analysis)
/// and has one generic type parameter: `S` -- state variant
/// _([`Defined`] or [`Undefined`](crate::state_variant::Undefined))_.
///
/// Depending on `S`, the `HumidAir` instance has different functionality.
///
/// Properties are calculated in accordance with **ASHRAE RP-1485**.
///
/// # State Validation
///
/// [`HumidAir::in_state`] and [`HumidAir::update`] eagerly validate inputs and the resulting
/// thermodynamic state via `CoolProp` before transitioning to or updating `HumidAir<Defined>`.
/// Individual property getters may still return [`HumidAirOutputError`] on valid extreme states
/// where a specific property is undefined or fails to converge (for example,
/// [`wet_bulb_temperature`](HumidAir::wet_bulb_temperature) at very high pressures or
/// supersaturated conditions).
///
/// # Thread Safety
///
/// [`HumidAir`] implements [`Send`] and [`Sync`], so shared references (`&HumidAir`) can be
/// accessed concurrently across threads. Both cached reads and uncached property calculations
/// proceed in parallel without holding cache locks across `CoolProp` calls.
///
/// # Equality
///
/// [`PartialEq`] compares the normalized, order-independent state-defining inputs and their exact
/// values rather than evaluating and comparing thermodynamic properties. For example,
/// [`HumidAirInput::altitude`](crate::io::HumidAirInput::altitude) is normalized to pressure and
/// input order does not matter (`(P, T, R)` equals `(T, R, P)`), whereas physically equivalent
/// states specified through different input combinations (such as `(P, T, R)` vs. `(P, T, W)`)
/// are not considered equal. Cached outputs do not affect equality. All `HumidAir<Undefined>`
/// instances are equal.
///
/// # See Also
///
/// - [Humid Air Properties](https://coolprop.org/fluid_properties/HumidAir.html)
#[derive(Debug)]
pub struct HumidAir<S: StateVariant = Defined> {
    update_request: Option<HumidAirUpdateRequest>,
    outputs: DenseOutputCache<HumidAirParam, HumidAirOutputError>,
    state: PhantomData<S>,
}

/// Error during [`HumidAir::update`] or [`HumidAir::in_state`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum HumidAirStateError {
    /// Specified inputs are invalid.
    #[error("specified inputs (`{0:?}`, `{1:?}`, `{2:?}`) are invalid")]
    InvalidInputs(HumidAirParam, HumidAirParam, HumidAirParam),

    /// Some of the specified input value is infinite or NaN.
    #[error("input values must be finite")]
    InvalidInputValue,

    /// Failed to update the humid air state due to unsupported inputs or invalid state.
    #[error("failed to update the humid air state: {0}")]
    UpdateFailed(#[from] CoolPropError),
}

/// Error during calculation of the [`HumidAir`] output parameter value.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum HumidAirOutputError {
    /// Specified output parameter is not available.
    #[error("specified output parameter `{0:?}` is not available")]
    UnavailableOutput(HumidAirParam),

    /// Failed to calculate the output parameter value.
    #[error("failed to calculate the output value of `{0:?}`: {1}")]
    CalculationFailed(HumidAirParam, #[source] CoolPropError),
}

#[cfg(test)]
mod tests {
    use static_assertions::assert_impl_all;

    use super::*;
    use crate::state_variant::Undefined;

    assert_impl_all!(HumidAir<Undefined>: Send, Sync);
    assert_impl_all!(HumidAir: Send, Sync);
}
