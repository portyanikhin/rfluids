use std::fmt::Display;

use crate::{
    config::ConfigError,
    fluid::{
        FluidBuildError, FluidOutputError, FluidPhaseError, FluidStateError, FluidUpdateOutputError,
    },
    humid_air::{HumidAirOutputError, HumidAirStateError},
    io::{AltitudeError, FluidInputPairError},
    native::CoolPropError,
    substance::{BinaryMixError, CustomMixError},
};

/// Convenience [`Result`](std::result::Result) type alias defaulting the error type to [`Error`].
///
/// # Examples
///
/// ```
/// use rfluids::prelude::*;
///
/// fn water_density(pressure: f64, temperature: f64) -> rfluids::Result<f64> {
///     let water = Fluid::from(Pure::Water)
///         .in_state(FluidInput::pressure(pressure), FluidInput::temperature(temperature))?;
///     Ok(water.density()?)
/// }
///
/// assert!(water_density(101_325.0, 293.15).is_ok());
/// ```
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Superset of all possible errors that can occur in the library.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// `CoolProp` error.
    #[error(transparent)]
    CoolProp(#[from] CoolPropError),

    /// Error during parsing or converting a value into an `rfluids` enum.
    #[error(transparent)]
    Parse(#[from] ParseError),

    /// Error during [`config::set`](crate::config::set) or [`config::update`](crate::config::update).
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

    /// Error during [`Fluid::update_with_output`](crate::fluid::Fluid::update_with_output)
    /// or [`Fluid::update_with_outputs`](crate::fluid::Fluid::update_with_outputs).
    #[error(transparent)]
    FluidUpdateOutput(#[from] FluidUpdateOutputError),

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

/// Error returned when parsing or converting a value into an `rfluids` enum fails.
#[derive(Clone, Debug, Eq, Hash, PartialEq, thiserror::Error)]
#[error("failed to parse `{value}` as `{target}`: no matching variant")]
pub struct ParseError {
    target: &'static str,
    value: String,
}

impl ParseError {
    /// Name of the target `rfluids` enum type (e.g., `"Pure"`, `"Phase"`).
    #[must_use]
    pub fn target(&self) -> &'static str {
        self.target
    }

    /// Invalid input value that failed to parse or convert.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    pub(crate) fn new<T>(value: impl Display) -> Self {
        let full = std::any::type_name::<T>();
        let target = full.rsplit("::").next().unwrap();
        Self { target, value: value.to_string() }
    }
}

#[cfg(test)]
mod tests {
    mod parse_error {
        use crate::{io::Phase, substance::Pure};

        #[test]
        fn from_str() {
            // When
            let err = Pure::try_from("mtn dew").unwrap_err();

            // Then
            assert_eq!(err.target(), "Pure");
            assert_eq!(err.value(), "mtn dew");
            assert_eq!(err.to_string(), "failed to parse `mtn dew` as `Pure`: no matching variant");
        }

        #[test]
        fn from_numeric() {
            // When
            let err = Phase::try_from(255u8).unwrap_err();

            // Then
            assert_eq!(err.target(), "Phase");
            assert_eq!(err.value(), "255");
            assert_eq!(err.to_string(), "failed to parse `255` as `Phase`: no matching variant");

            // When
            let err = Phase::try_from(f64::NAN).unwrap_err();

            // Then
            assert_eq!(err.target(), "Phase");
            assert_eq!(err.value(), "NaN");
            assert_eq!(err.to_string(), "failed to parse `NaN` as `Phase`: no matching variant");
        }
    }
}
