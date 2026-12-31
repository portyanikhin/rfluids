//! `CoolProp` inputs/outputs.
//!
//! This module provides functionality for handling `CoolProp`-related input/output operations.
//! It includes types and utilities for working with fluid parameters, humid air parameters,
//! and phase states.
//!
//! # Types
//!
//! The main types provided by this module are:
//!
//! - [`FluidParam`] -- non-trivial fluid parameters (e.g., pressure, temperature, etc.)
//! - [`FluidTrivialParam`] -- trivial fluid parameters (e.g., molar mass, critical pressure, etc.)
//! - [`FluidInputPair`] -- valid combinations of two fluid parameters (e.g., pressure-temperature,
//!   pressure-enthalpy, etc.) used to define a thermodynamic state
//! - [`FluidInput`] -- fluid input parameter with specified value
//! - [`HumidAirParam`] -- humid air parameters
//! - [`HumidAirInput`] -- humid air input parameter with specified value
//! - [`Phase`] -- phase state of the fluid
//! - [`ConfigKey`] -- `CoolProp` configuration keys (e.g., `ENABLE_SUPERANCILLARIES`,
//!   `CRITICAL_SPLINES_ENABLED`, etc.)
//! - [`ConfigValue`] -- `CoolProp` configuration value (boolean, float, character, or optional
//!   path)
//! - [`GlobalParam`] -- global `CoolProp` parameters (e.g., version, home path, substance list,
//!   etc.)
//! - [`SubstanceParam`] -- substance-specific parameters (e.g., name, aliases, CAS number, chemical
//!   formula, etc.)

mod config;
mod fluid_input;
mod fluid_input_pair;
mod fluid_param;
mod global_param;
mod humid_air_input;
mod humid_air_param;
mod input;
mod phase;
mod substance_param;

pub use config::*;
pub use fluid_input::*;
pub use fluid_input_pair::*;
pub use fluid_param::*;
pub use global_param::*;
pub use humid_air_input::*;
pub use humid_air_param::*;
pub use input::*;
pub use phase::*;
pub use substance_param::*;

use crate::ParseError;

pub(crate) fn try_from<T: TryFrom<u8, Error = ParseError>>(value: f64) -> Result<T, ParseError> {
    if !(f64::from(u8::MIN)..=f64::from(u8::MAX)).contains(&value) || value.fract() != 0.0 {
        return Err(ParseError::new::<T>(value));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "value is checked to be an exact integer in `u8::MIN..=u8::MAX`"
    )]
    let raw = value as u8;
    T::try_from(raw).map_err(|_| ParseError::new::<T>(value))
}
