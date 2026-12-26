use crate::{
    config::ConfigError,
    fluid::{FluidBuildError, FluidOutputError, FluidPhaseError, FluidStateError},
    humid_air::{HumidAirOutputError, HumidAirStateError},
    io::{AltitudeError, FluidInputPairError},
    native::CoolPropError,
    substance::{BinaryMixError, CustomMixError},
};

/// Superset of all possible errors that can occur in the library.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// `CoolProp` error.
    #[error(transparent)]
    CoolProp(#[from] CoolPropError),

    /// Error during [`config::update`](crate::config::update).
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// Error during creation of [`BinaryMix`](crate::substance::BinaryMix).
    #[error(transparent)]
    BinaryMix(#[from] BinaryMixError),

    /// Error during creation of [`CustomMix`](crate::substance::CustomMix).
    #[error(transparent)]
    CustomMix(#[from] CustomMixError),

    /// Error during building of the [`Fluid`](crate::fluid::Fluid).
    #[error(transparent)]
    FluidBuild(#[from] FluidBuildError),

    /// Error during specifying the phase for a [`Fluid`](crate::fluid::Fluid).
    #[error(transparent)]
    FluidPhase(#[from] FluidPhaseError),

    /// Error during [`FluidInputPair::try_from`](crate::io::FluidInputPair::try_from).
    #[error(transparent)]
    FluidInputPair(#[from] FluidInputPairError),

    /// Error during [`Fluid::update`](crate::fluid::Fluid::update)
    /// or [`Fluid::in_state`](crate::fluid::Fluid::in_state).
    #[error(transparent)]
    FluidState(#[from] FluidStateError),

    /// Error during calculation of the [`Fluid`](crate::fluid::Fluid) output parameter value.
    #[error(transparent)]
    FluidOutput(#[from] FluidOutputError),

    /// Error during [`HumidAirInput::altitude`](crate::io::HumidAirInput::altitude).
    #[error(transparent)]
    Altitude(#[from] AltitudeError),

    /// Error during [`HumidAir::update`](crate::humid_air::HumidAir::update)
    /// or [`HumidAir::in_state`](crate::humid_air::HumidAir::in_state).
    #[error(transparent)]
    HumidAirState(#[from] HumidAirStateError),

    /// Error during calculation of the [`HumidAir`](crate::humid_air::HumidAir)
    /// output parameter value.
    #[error(transparent)]
    HumidAirOutput(#[from] HumidAirOutputError),
}
