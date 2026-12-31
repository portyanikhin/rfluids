use core::ffi::c_long;
use std::{borrow::Cow, marker::PhantomData};

use coolprop_sys::{COOLPROP, bindings};

use super::{
    CoolPropError, Result,
    common::{
        ErrorBuffer, PhantomUnsync, c_string_trimmed, check_finite, factory_requires_exclusive,
        state_requires_exclusive,
    },
};
use crate::substance::{Substance, SubstanceWithBackend};

/// `CoolProp` thread safe low-level API.
#[derive(Debug)]
pub struct AbstractState {
    handle: c_long,
    exclusive: bool,
    marker: PhantomUnsync,
}

impl AbstractState {
    /// Creates and returns a new [`AbstractState`] instance
    /// with specified backend and substance names.
    ///
    /// # Arguments
    ///
    /// - `backend_name` -- name of the backend _(raw [`&str`](str) or
    ///   [`Backend::name`](crate::fluid::backend::Backend::name))_
    /// - `composition_id` -- names of the substance components separated by the `&` symbol or just
    ///   a single substance name _(raw [`&str`](str) or
    ///   [`Substance::composition_id`](crate::substance::Substance::composition_id))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// For pure substances:
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water = AbstractState::new("HEOS", "Water");
    /// assert!(water.is_ok());
    /// ```
    ///
    /// For incompressible binary mixtures:
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let propylene_glycol = AbstractState::new("INCOMP", "MPG");
    /// assert!(propylene_glycol.is_ok());
    /// ```
    ///
    /// For mixtures:
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mixture = AbstractState::new("HEOS", "Water&Ethanol");
    /// assert!(mixture.is_ok());
    /// ```
    ///
    /// # See Also
    ///
    /// - [CoolProp Low-Level API](https://coolprop.org/coolprop/LowLevelAPI.html)
    /// - [Pure and Pseudo-Pure Substances](https://coolprop.org/fluid_properties/PurePseudoPure.html)
    /// - [Incompressible Substances](https://coolprop.org/fluid_properties/Incompressibles.html)
    /// - [Predefined Mixtures](https://coolprop.org/coolprop/HighLevelAPI.html#predefined-mixtures)
    /// - [`Substance`]
    pub fn new(
        backend_name: impl AsRef<str>,
        composition_id: impl AsRef<str>,
    ) -> Result<AbstractState> {
        let backend_name = backend_name.as_ref().trim();
        let factory_exclusive = factory_requires_exclusive(backend_name);
        let state_exclusive = state_requires_exclusive(backend_name);
        let backend_name = c_string_trimmed("backend_name", backend_name)?;
        let composition_id = c_string_trimmed("composition_id", composition_id)?;
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        let factory = |coolprop: &bindings::CoolProp| unsafe {
            coolprop.AbstractState_factory(
                backend_name.as_ptr(),
                composition_id.as_ptr(),
                err_code,
                err_message,
                err_buffer_capacity,
            )
        };
        let handle = if factory_exclusive {
            let coolprop = COOLPROP.exclusive_access();
            factory(&coolprop)
        } else {
            let coolprop = COOLPROP.shared_access();
            factory(&coolprop)
        };
        err_buffer.into_result()?;
        Ok(Self { handle, exclusive: state_exclusive, marker: PhantomData })
    }

    /// Set the fractions _(mole, mass or volume)_[^note].
    ///
    /// [^note]:  It will be defined automatically, depending on the specified backend.
    /// For example, the `"HEOS"` backend uses mole fractions, while the `"INCOMP"` backend
    /// uses mass or volume fractions, depending on which substance is specified.
    ///
    /// # Arguments
    ///
    /// - `fractions` -- substance fractions **\[dimensionless, from 0 to 1 each\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
    ///
    /// # Panics
    ///
    /// Panics if `fractions.len()` exceeds [`c_long::MAX`].
    ///
    /// # Examples
    ///
    /// For incompressible binary mixtures:
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut propylene_glycol = AbstractState::new("INCOMP", "MPG")?;
    /// let res = propylene_glycol.set_fractions(&[0.6]);
    /// assert!(res.is_ok());
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// For custom mixtures:
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut mixture = AbstractState::new("HEOS", "Water&Ethanol")?;
    /// let res = mixture.set_fractions(&[0.8, 0.2]);
    /// assert!(res.is_ok());
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    pub fn set_fractions(&mut self, fractions: &[f64]) -> Result<()> {
        for &fraction in fractions {
            check_finite("fractions", fraction)?;
        }
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        let len =
            c_long::try_from(fractions.len()).expect("fractions length should fit into `c_long`");
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_set_fractions(
                self.handle,
                fractions.as_ptr(),
                len,
                err_code,
                err_message,
                err_buffer_capacity,
            );
        });
        err_buffer.into_result()
    }

    /// Update the state of the fluid.
    ///
    /// # Arguments
    ///
    /// - `input_pair_key` -- input pair key _(raw [`u8`] or
    ///   [`FluidInputPair`](crate::io::FluidInputPair))_
    /// - `input1` -- value of the first input property **\[SI units\]**
    /// - `input2` -- value of the second input property **\[SI units\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = AbstractState::new("HEOS", "Water")?;
    /// let res = water.update(FluidInputPair::PT, 101_325.0, 293.15);
    /// assert!(res.is_ok());
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`FluidInputPair`](crate::io::FluidInputPair)
    pub fn update(
        &mut self,
        input_pair_key: impl Into<u8>,
        input1: f64,
        input2: f64,
    ) -> Result<()> {
        check_finite("input1", input1)?;
        check_finite("input2", input2)?;
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_update(
                self.handle,
                c_long::from(input_pair_key.into()),
                input1,
                input2,
                err_code,
                err_message,
                err_buffer_capacity,
            );
        });
        err_buffer.into_result()
    }

    /// Update the state of the fluid and return one output parameter value **\[SI units\]**
    /// in a single native call.
    ///
    /// This is faster than calling [`update`](Self::update) followed by
    /// [`keyed_output`](Self::keyed_output), because it avoids a second FFI transition.
    ///
    /// # Arguments
    ///
    /// - `input_pair_key` -- input pair key _(raw [`u8`] or
    ///   [`FluidInputPair`](crate::io::FluidInputPair))_
    /// - `input1` -- value of the first input property **\[SI units\]**
    /// - `input2` -- value of the second input property **\[SI units\]**
    /// - `key` -- output parameter key _(raw [`u8`], [`FluidParam`](crate::io::FluidParam) or
    ///   [`FluidTrivialParam`](crate::io::FluidTrivialParam))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs or if the output is not finite.
    pub fn update_and_keyed_output(
        &mut self,
        input_pair_key: impl Into<u8>,
        input1: f64,
        input2: f64,
        key: impl Into<u8>,
    ) -> Result<f64> {
        check_finite("input1", input1)?;
        check_finite("input2", input2)?;
        let input_pair = input_pair_key.into();
        let key = key.into();
        let value1 = [input1];
        let value2 = [input2];
        let mut out = [f64::NAN];
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_update_and_1_out(
                self.handle,
                c_long::from(input_pair),
                value1.as_ptr(),
                value2.as_ptr(),
                1,
                c_long::from(key),
                out.as_mut_ptr(),
                err_code,
                err_message,
                err_buffer_capacity,
            );
        });
        err_buffer.into_result()?;
        if out[0].is_finite() {
            return Ok(out[0]);
        }
        // CoolProp swallows per-element update/output exceptions in the batch APIs and leaves
        // the output slot unchanged. Re-run separately on failure to report the exact error.
        self.update(input_pair, input1, input2)?;
        let value = self.keyed_output(key)?;
        if !value.is_finite() {
            return Err(CoolPropError::NonFiniteKeyedOutput { key });
        }
        Ok(value)
    }

    /// Update the state of the fluid and return up to five output parameter values
    /// **\[SI units\]** in a single native call.
    ///
    /// This avoids repeated FFI transitions and repeated state updates when several outputs
    /// are needed for the same state. For more than five outputs, the update is performed once
    /// and the remaining outputs are queried via [`keyed_output`](Self::keyed_output).
    ///
    /// # Arguments
    ///
    /// - `input_pair_key` -- input pair key _(raw [`u8`] or
    ///   [`FluidInputPair`](crate::io::FluidInputPair))_
    /// - `input1` -- value of the first input property **\[SI units\]**
    /// - `input2` -- value of the second input property **\[SI units\]**
    /// - `keys` -- output parameter keys _(raw [`u8`], [`FluidParam`](crate::io::FluidParam) or
    ///   [`FluidTrivialParam`](crate::io::FluidTrivialParam))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs or if any output is not finite.
    pub fn update_and_keyed_outputs<const N: usize, K: Into<u8>>(
        &mut self,
        input_pair_key: impl Into<u8>,
        input1: f64,
        input2: f64,
        keys: [K; N],
    ) -> Result<[f64; N]> {
        if N == 0 {
            self.update(input_pair_key, input1, input2)?;
            return Ok([0.0; N]);
        }
        let keys = keys.map(Into::into);
        if N == 1 {
            let value = self.update_and_keyed_output(input_pair_key, input1, input2, keys[0])?;
            let mut result = [0.0; N];
            result[0] = value;
            return Ok(result);
        }
        check_finite("input1", input1)?;
        check_finite("input2", input2)?;
        if N > 5 {
            self.update(input_pair_key, input1, input2)?;
            let mut result = [0.0; N];
            for (index, key) in keys.into_iter().enumerate() {
                result[index] = self.keyed_output(key)?;
            }
            return Ok(result);
        }
        let input_pair = input_pair_key.into();
        let value1 = [input1];
        let value2 = [input2];
        let mut outputs = [0 as c_long; 5];
        for (native, key) in outputs.iter_mut().zip(keys) {
            *native = c_long::from(key);
        }
        for index in N..5 {
            outputs[index] = outputs[0];
        }
        let mut out = [f64::NAN; 5];
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_update_and_5_out(
                self.handle,
                c_long::from(input_pair),
                value1.as_ptr(),
                value2.as_ptr(),
                1,
                outputs.as_mut_ptr(),
                &raw mut out[0],
                &raw mut out[1],
                &raw mut out[2],
                &raw mut out[3],
                &raw mut out[4],
                err_code,
                err_message,
                err_buffer_capacity,
            );
        });
        err_buffer.into_result()?;
        if out[..N].iter().all(|value| value.is_finite()) {
            let mut result = [0.0; N];
            result.copy_from_slice(&out[..N]);
            return Ok(result);
        }
        // CoolProp swallows per-element exceptions in the batch APIs and leaves output slots
        // unchanged. Re-run separately on failure to report the exact error.
        self.update(input_pair, input1, input2)?;
        let mut result = [0.0; N];
        for (index, key) in keys.into_iter().enumerate() {
            let value = self.keyed_output(key)?;
            if !value.is_finite() {
                return Err(CoolPropError::NonFiniteKeyedOutput { key });
            }
            result[index] = value;
        }
        Ok(result)
    }

    /// Returns an output parameter value **\[SI units\]**
    ///
    /// # Arguments
    ///
    /// - `key` -- output parameter key _(raw [`u8`], [`FluidParam`](crate::io::FluidParam) or
    ///   [`FluidTrivialParam`](crate::io::FluidTrivialParam))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for non-trivial outputs with undefined state or invalid inputs.
    ///
    /// # Examples
    ///
    /// ## Pure substances
    ///
    /// To calculate the specific heat **\[J/kg/K\]** of saturated water vapor at _1 atm_:
    ///
    /// ```
    /// use approx::assert_relative_eq;
    /// use rfluids::prelude::*;
    ///
    /// let mut water = AbstractState::new("HEOS", "Water")?;
    /// water.update(FluidInputPair::PQ, 101_325.0, 1.0)?;
    /// let res = water.keyed_output(FluidParam::CpMass)?;
    /// assert_relative_eq!(res, 2_079.937_085_633_241, max_relative = 1e-6);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// ## Incompressible binary mixtures
    ///
    /// To calculate the dynamic viscosity **\[Pa·s\]** of propylene glycol aqueous solution
    /// with _60 %_ mass fraction at _100 kPa_ and _-20 °C_:
    ///
    /// ```
    /// use approx::assert_relative_eq;
    /// use rfluids::prelude::*;
    ///
    /// let mut propylene_glycol = AbstractState::new("INCOMP", "MPG")?;
    /// propylene_glycol.set_fractions(&[0.6])?;
    /// propylene_glycol.update(FluidInputPair::PT, 100e3, 253.15)?;
    /// let res = propylene_glycol.keyed_output(FluidParam::DynamicViscosity)?;
    /// assert_relative_eq!(res, 0.139_073_910_539_388_47, max_relative = 1e-6);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// ## Custom mixtures
    ///
    /// To calculate the density **\[kg/m³\]** of ethanol aqueous solution
    /// (with ethanol _20 %_ mole fraction) at _200 kPa_ and _4 °C_:
    ///
    /// ```
    /// use approx::assert_relative_eq;
    /// use rfluids::prelude::*;
    ///
    /// let mut mixture = AbstractState::new("HEOS", "Water&Ethanol")?;
    /// mixture.set_fractions(&[0.8, 0.2])?;
    /// mixture.update(FluidInputPair::PT, 200e3, 277.15)?;
    /// let res = mixture.keyed_output(FluidParam::DMass)?;
    /// assert_relative_eq!(res, 944.757_029_911_081_5, max_relative = 1e-6);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`FluidParam`](crate::io::FluidParam)
    /// - [`FluidTrivialParam`](crate::io::FluidTrivialParam)
    pub fn keyed_output(&self, key: impl Into<u8>) -> Result<f64> {
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        let key = key.into();
        let value = self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_keyed_output(
                self.handle,
                c_long::from(key),
                err_code,
                err_message,
                err_buffer_capacity,
            )
        });
        err_buffer.into_result()?;
        if !value.is_finite() {
            return Err(CoolPropError::NonFiniteKeyedOutput { key });
        }
        Ok(value)
    }

    /// Specify the phase state for all further calculations.
    ///
    /// # Arguments
    ///
    /// - `phase` -- phase state _(raw [`&str`](str) or [`Phase`](crate::io::Phase))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = AbstractState::new("HEOS", "Water")?;
    /// water.specify_phase(Phase::Liquid)?;
    /// let mut res = water.update(FluidInputPair::PT, 101_325.0, 293.15);
    /// assert!(res.is_ok());
    /// water.specify_phase(Phase::Gas)?;
    /// res = water.update(FluidInputPair::PT, 101_325.0, 293.15);
    /// assert!(res.is_err());
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [Imposing the Phase (Optional)](https://coolprop.org/coolprop/HighLevelAPI.html#imposing-the-phase-optional)
    /// - [`Phase`](crate::io::Phase)
    pub fn specify_phase(&mut self, phase: impl AsRef<str>) -> Result<()> {
        let phase = c_string_trimmed("phase", phase)?;
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_specify_phase(
                self.handle,
                phase.as_ptr(),
                err_code,
                err_message,
                err_buffer_capacity,
            );
        });
        err_buffer.into_result()
    }

    /// Unspecify the phase state and go back to calculating it based on the inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = AbstractState::new("HEOS", "Water")?;
    /// water.specify_phase(Phase::Gas)?;
    /// let mut res = water.update(FluidInputPair::PT, 101_325.0, 293.15);
    /// assert!(res.is_err());
    /// water.unspecify_phase();
    /// res = water.update(FluidInputPair::PT, 101_325.0, 293.15);
    /// assert!(res.is_ok());
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [Imposing the Phase (Optional)](https://coolprop.org/coolprop/HighLevelAPI.html#imposing-the-phase-optional)
    pub fn unspecify_phase(&mut self) {
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_unspecify_phase(
                self.handle,
                err_code,
                err_message,
                err_buffer_capacity,
            );
        });
    }

    fn with_coolprop<T>(&self, call: impl FnOnce(&bindings::CoolProp) -> T) -> T {
        if self.exclusive {
            let coolprop = COOLPROP.exclusive_access();
            call(&coolprop)
        } else {
            let coolprop = COOLPROP.shared_access();
            call(&coolprop)
        }
    }
}

impl TryFrom<&SubstanceWithBackend> for AbstractState {
    type Error = CoolPropError;

    /// Tries to create and return a new [`AbstractState`] instance
    /// from a borrowed [`SubstanceWithBackend`].
    ///
    /// For [`CustomMix`](crate::substance::CustomMix), components are converted to mole fractions
    /// and ordered consistently with
    /// [`Substance::composition_id`](crate::substance::Substance::composition_id).
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid backends or unsupported mixtures.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water = Substance::from(Pure::Water).into_with_backend(BaseBackend::If97);
    /// assert!(AbstractState::try_from(&water).is_ok());
    /// ```
    fn try_from(value: &SubstanceWithBackend) -> Result<Self> {
        let (component_names, fractions): (Cow<'static, str>, Option<Vec<f64>>) =
            match &value.substance {
                Substance::Pure(pure) => (Cow::Borrowed(pure.into()), None),
                Substance::IncompPure(incomp_pure) => (Cow::Borrowed(incomp_pure.into()), None),
                Substance::PredefinedMix(predefined_mix) => {
                    (Cow::Borrowed(predefined_mix.into()), None)
                }
                Substance::BinaryMix(binary_mix) => {
                    (Cow::Borrowed(binary_mix.kind().into()), Some(vec![binary_mix.fraction()]))
                }
                Substance::CustomMix(custom_mix) => {
                    let (components, fractions): (Vec<&'static str>, Vec<f64>) = custom_mix
                        .sorted_mole_components()
                        .into_iter()
                        .map(|(pure, fraction)| (<&'static str>::from(pure), fraction))
                        .unzip();
                    (Cow::Owned(components.join("&")), Some(fractions))
                }
            };
        let mut backend = AbstractState::new(value.backend.name(), component_names)?;
        match fractions {
            Some(fractions) => backend.set_fractions(&fractions).map(|()| backend),
            None => Ok(backend),
        }
    }
}

impl TryFrom<SubstanceWithBackend> for AbstractState {
    type Error = CoolPropError;

    /// Tries to create and return a new [`AbstractState`] instance
    /// from an owned [`SubstanceWithBackend`].
    ///
    /// For [`CustomMix`](crate::substance::CustomMix), components are converted to mole fractions
    /// and ordered consistently with
    /// [`Substance::composition_id`](crate::substance::Substance::composition_id).
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid backends or unsupported mixtures.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water = Substance::from(Pure::Water).into_with_backend(BaseBackend::If97);
    /// assert!(AbstractState::try_from(water).is_ok());
    /// ```
    fn try_from(value: SubstanceWithBackend) -> Result<Self> {
        Self::try_from(&value)
    }
}

impl Drop for AbstractState {
    fn drop(&mut self) {
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        self.with_coolprop(|coolprop| unsafe {
            coolprop.AbstractState_free(self.handle, err_code, err_message, err_buffer_capacity);
        });
        // `Drop` cannot report a cleanup error. A valid, uniquely owned handle is freed exactly
        // once; any error here indicates an invariant violation or external raw-API interference.
        let _cleanup_result = err_buffer.into_result();
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::Barrier, thread};

    use rayon::prelude::*;
    use rstest::*;
    use static_assertions::{assert_impl_all, assert_not_impl_any};

    use super::*;
    use crate::{
        fluid::backend::BaseBackend,
        io::{FluidInputPair, FluidParam, Phase},
        native::common::StringBuffer,
        substance::*,
        test::assert_relative_eq,
    };

    assert_impl_all!(AbstractState: Send);
    assert_not_impl_any!(AbstractState: Sync, Clone);

    #[derive(Clone, Copy)]
    struct SharedBackendCase {
        backend: &'static str,
        substance: &'static str,
        fraction: Option<f64>,
        input_pair: FluidInputPair,
        input1: f64,
        input2: f64,
    }

    #[test]
    fn thread_safety() {
        // Given
        let backend = "HEOS";
        let substance = "Water";
        let pressure_range = 101_000..101_500;
        let quality = 0.0;

        // When
        let res: Vec<Result<f64>> = pressure_range
            .into_par_iter()
            .map(move |p| {
                let mut sut = AbstractState::new(backend, substance).unwrap();
                sut.specify_phase(Phase::TwoPhase).unwrap();
                sut.update(FluidInputPair::PQ, p.into(), quality).unwrap();
                sut.keyed_output(FluidParam::T)
            })
            .collect();

        // Then
        assert!(res.iter().all(Result::is_ok));
    }

    #[test]
    fn thread_safety_shared_backends() {
        // Given
        const CASES: [SharedBackendCase; 6] = [
            SharedBackendCase {
                backend: "HEOS",
                substance: "Water",
                fraction: None,
                input_pair: FluidInputPair::PT,
                input1: 101_325.0,
                input2: 300.0,
            },
            SharedBackendCase {
                backend: "INCOMP",
                substance: "MPG",
                fraction: Some(0.4),
                input_pair: FluidInputPair::PT,
                input1: 101_325.0,
                input2: 300.0,
            },
            SharedBackendCase {
                backend: "IF97",
                substance: "Water",
                fraction: None,
                input_pair: FluidInputPair::PT,
                input1: 101_325.0,
                input2: 300.0,
            },
            SharedBackendCase {
                backend: "SRK",
                substance: "Propane",
                fraction: None,
                input_pair: FluidInputPair::PT,
                input1: 101_325.0,
                input2: 300.0,
            },
            SharedBackendCase {
                backend: "PR",
                substance: "Propane",
                fraction: None,
                input_pair: FluidInputPair::PT,
                input1: 101_325.0,
                input2: 300.0,
            },
            SharedBackendCase {
                backend: "PCSAFT",
                substance: "METHANE",
                fraction: None,
                input_pair: FluidInputPair::DMolarT,
                input1: 40.0,
                input2: 300.0,
            },
        ];
        const CALLS_PER_THREAD: usize = 16;

        fn density(case: SharedBackendCase) -> f64 {
            let mut state = AbstractState::new(case.backend, case.substance)
                .expect("shared backend state should be created");
            if let Some(fraction) = case.fraction {
                state.set_fractions(&[fraction]).expect("fractions should be set");
            }
            state
                .update(case.input_pair, case.input1, case.input2)
                .expect("shared backend state should be updated");
            state.keyed_output(FluidParam::DMass).expect("density should be calculated")
        }

        let expected = CASES.iter().copied().map(density).collect::<Vec<_>>();
        let barrier = Barrier::new(CASES.len());

        // When
        let actual = thread::scope(|scope| {
            let threads = CASES
                .into_iter()
                .enumerate()
                .map(|(case_index, case)| {
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        let values =
                            (0..CALLS_PER_THREAD).map(|_| density(case)).collect::<Vec<_>>();
                        (case_index, values)
                    })
                })
                .collect::<Vec<_>>();
            threads
                .into_iter()
                .map(|thread| thread.join().expect("calculation thread should not panic"))
                .collect::<Vec<_>>()
        });

        // Then
        for (case_index, values) in actual {
            for actual in values {
                assert_relative_eq!(actual, expected[case_index]);
            }
        }
    }

    #[rstest]
    #[case("HEOS", false, false)]
    #[case(" heos ", false, false)]
    #[case("INCOMP", false, false)]
    #[case("IF97", false, false)]
    #[case("SRK", false, false)]
    #[case("PR", false, false)]
    #[case("PCSAFT", false, false)]
    #[case("VTPR", true, false)]
    #[case(" vtpr ", true, false)]
    #[case("REFPROP", true, true)]
    #[case("TTSE&HEOS", true, true)]
    #[case("BICUBIC&HEOS", true, true)]
    #[case("SVDSBTL&HEOS", true, false)]
    #[case(" svdsbtl&if97 ", true, false)]
    #[case("SVDSBTL&REFPROP", true, true)]
    #[case("UNKNOWN", true, true)]
    fn backend_access_classification(
        #[case] backend: &str,
        #[case] expected_factory_exclusive: bool,
        #[case] expected_state_exclusive: bool,
    ) {
        // Given
        let expected = (expected_factory_exclusive, expected_state_exclusive);

        // When
        let actual = (factory_requires_exclusive(backend), state_requires_exclusive(backend));

        // Then
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case("HEOS", "Water")]
    #[case("INCOMP", "MPG")]
    #[case("HEOS", "Water&Ethanol")]
    fn new_valid_inputs(#[case] backend_name: &str, #[case] substance_names: &str) {
        // When
        let res = AbstractState::new(backend_name, substance_names);

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    #[case(
        "Hello, World!",
        "Water",
        "Error: Invalid backend name [Hello, World!] to factory function"
    )]
    #[case(
        "INCOMP",
        "Hello, World!",
        "Error: key [Hello, World!] was not found in string_to_index_map \
        in JSONIncompressibleLibrary"
    )]
    #[case(
        "HEOS",
        "Water+Ethanol",
        "Error: key [Water+Ethanol] was not found in string_to_index_map \
        in JSONFluidLibrary"
    )]
    fn new_invalid_inputs(
        #[case] backend_name: &str,
        #[case] substance_names: &str,
        #[case] expected_message: &str,
    ) {
        // When
        let res = AbstractState::new(backend_name, substance_names).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::Native(expected_message.into()));
    }

    #[test]
    fn new_error_without_native_message() {
        // Given
        const OVERSIZED_ERROR_MARKER_LENGTH: usize = 1_000;
        let backend_name = "X".repeat(OVERSIZED_ERROR_MARKER_LENGTH);

        // When
        let res = AbstractState::new(backend_name.as_str(), "Water").unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "CoolProp native call failed with error code 2 and no error message".into()
            )
        );
    }

    #[test]
    fn new_interior_nul_backend_name() {
        // When
        let res = AbstractState::new("HEOS\0", "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "backend_name", pos: 4 });
    }

    #[test]
    fn new_interior_nul_composition_id() {
        // When
        let res = AbstractState::new("HEOS", "Water\0").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "composition_id", pos: 5 });
    }

    #[test]
    fn set_fractions_valid_input() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water&Ethanol").unwrap();

        // When
        let res = sut.set_fractions(&[0.6, 0.4]);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn set_fractions_invalid_input() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water&Ethanol").unwrap();

        // When
        let res = sut.set_fractions(&[0.6, 0.4, 0.6]).unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "Error: size of mole fraction vector [3] \
                does not equal that of component vector [2]"
                    .into()
            )
        );
    }

    #[rstest]
    #[case("INCOMP", "MPG", |v| vec![v])]
    #[case("HEOS", "Water&Ethanol", |v| vec![v, 0.5])]
    #[case("HEOS", "Water&Ethanol", |v| vec![0.5, v])]
    fn set_fractions_non_finite(
        #[case] backend: &str,
        #[case] composition_id: &str,
        #[case] fractions: fn(f64) -> Vec<f64>,
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // Given
        let mut sut = AbstractState::new(backend, composition_id).unwrap();
        let fractions = fractions(value);

        // When
        let res = sut.set_fractions(&fractions).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "fractions" });
    }

    #[test]
    fn update_valid_inputs() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.update(FluidInputPair::PT, 101_325.0, 293.15);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn update_invalid_inputs() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.update(FluidInputPair::PQ, 101_325.0, -1.0).unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native("Error: Input vapor quality [Q] must be between 0 and 1".into())
        );
    }

    #[rstest]
    fn update_non_finite_input1(
        #[values("HEOS", "IF97")] backend: &str,
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // Given
        let mut sut = AbstractState::new(backend, "Water").unwrap();

        // When
        let res = sut.update(FluidInputPair::PT, value, 293.15).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input1" });
    }

    #[rstest]
    fn update_non_finite_input2(
        #[values("HEOS", "IF97")] backend: &str,
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // Given
        let mut sut = AbstractState::new(backend, "Water").unwrap();

        // When
        let res = sut.update(FluidInputPair::PT, 101_325.0, value).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input2" });
    }

    #[test]
    fn update_and_keyed_output_valid() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut
            .update_and_keyed_output(FluidInputPair::PT, 101_325.0, 293.15, FluidParam::DMass)
            .unwrap();

        // Then
        assert_relative_eq!(res, 998.207_150_467_928_4);
    }

    #[test]
    fn update_and_keyed_outputs_valid() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let [density, specific_heat, pressure] = sut
            .update_and_keyed_outputs(
                FluidInputPair::PT,
                101_325.0,
                293.15,
                [FluidParam::DMass, FluidParam::CpMass, FluidParam::P],
            )
            .unwrap();

        // Then
        assert_relative_eq!(density, 998.207_150_467_928_4);
        assert_relative_eq!(specific_heat, 4_184.050_924_523_541);
        assert_relative_eq!(pressure, 101_325.000_030_278_93);
    }

    #[test]
    fn update_and_keyed_outputs_empty_and_more_than_five() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let empty = sut
            .update_and_keyed_outputs::<0, FluidParam>(FluidInputPair::PT, 101_325.0, 293.15, [])
            .unwrap();
        let six = sut
            .update_and_keyed_outputs(
                FluidInputPair::PT,
                101_325.0,
                293.15,
                [
                    FluidParam::DMass,
                    FluidParam::CpMass,
                    FluidParam::P,
                    FluidParam::HMass,
                    FluidParam::SMass,
                    FluidParam::T,
                ],
            )
            .unwrap();

        // Then
        assert!(empty.is_empty());
        assert_relative_eq!(six[0], 998.207_150_467_928_4);
        assert_relative_eq!(six[2], 101_325.000_030_278_93);
        assert_relative_eq!(six[5], 293.15);
    }

    #[test]
    fn update_and_keyed_output_non_finite_input() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut
            .update_and_keyed_output(FluidInputPair::PT, f64::NAN, 293.15, FluidParam::DMass)
            .unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input1" });
    }

    #[test]
    fn update_and_keyed_output_non_finite_output() {
        // Given
        let mut sut = AbstractState::new("IF97", "Water").unwrap();

        // When
        let res = sut
            .update_and_keyed_output(FluidInputPair::PT, 101_325.0, 293.15, FluidParam::Delta)
            .unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteKeyedOutput { key: u8::from(FluidParam::Delta) });
    }

    #[test]
    fn update_and_keyed_output_invalid_state() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.update_and_keyed_output(FluidInputPair::PT, -1.0, 293.15, FluidParam::DMass);

        // Then
        assert!(res.is_err());
    }

    #[test]
    fn update_and_keyed_output_invalid_key() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.update_and_keyed_output(FluidInputPair::PT, 101_325.0, 293.15, 255);

        // Then
        assert!(res.is_err());
    }

    #[test]
    fn keyed_output_valid_state() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();
        sut.update(FluidInputPair::PQ, 101_325.0, 1.0).unwrap();

        // When
        let res = sut.keyed_output(FluidParam::CpMass).unwrap();

        // Then
        assert_relative_eq!(res, 2_079.937_085_633_241);
    }

    #[test]
    fn keyed_output_invalid_input() {
        // Given
        let sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.keyed_output(255).unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "Error: Unable to match the key [255] in get_parameter_information for info [short]"
                    .into()
            )
        );
    }

    #[test]
    fn keyed_output_non_trivial_with_not_defined_state() {
        // Given
        let sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.keyed_output(FluidParam::DMass).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteKeyedOutput { key: 40 });
    }

    #[test]
    fn specify_phase_valid() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        sut.specify_phase(Phase::Liquid).unwrap();
        let res1 = sut.update(FluidInputPair::PT, 101_325.0, 293.15);
        sut.specify_phase(Phase::Gas).unwrap();
        let res2 = sut.update(FluidInputPair::PT, 101_325.0, 293.15);

        // Then
        assert!(res1.is_ok());
        assert!(res2.is_err());
    }

    #[test]
    fn specify_phase_invalid() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.specify_phase("Hello, World!").unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "Error: Your input name [Hello, World!] is not valid \
                in get_phase_index (names are case sensitive)"
                    .into()
            )
        );
    }

    #[test]
    fn specify_phase_interior_nul() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        let res = sut.specify_phase("phase_liquid\0").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "phase", pos: 12 });
    }

    #[test]
    fn unspecify_phase() {
        // Given
        let mut sut = AbstractState::new("HEOS", "Water").unwrap();

        // When
        sut.specify_phase(Phase::Gas).unwrap();
        let res1 = sut.update(FluidInputPair::PT, 101_325.0, 293.15);
        sut.unspecify_phase();
        let res2 = sut.update(FluidInputPair::PT, 101_325.0, 293.15);

        // Then
        assert!(res1.is_err());
        assert!(res2.is_ok());
    }

    #[test]
    fn unspecify_phase_for_exclusive_state() {
        // Given
        let mut sut = AbstractState::new("TTSE&HEOS", "Water").unwrap();
        sut.specify_phase(Phase::Gas).unwrap();

        // When
        sut.unspecify_phase();
        let res = sut.update(FluidInputPair::PT, 101_325.0, 293.15);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn drop() {
        // Given
        let sut = AbstractState::new("HEOS", "Water").unwrap();
        let handle = sut.handle;

        // When
        std::mem::drop(sut);
        let mut err_buffer = ErrorBuffer::default();
        let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
        {
            let coolprop = COOLPROP.shared_access();
            unsafe {
                coolprop.AbstractState_free(handle, err_code, err_message, err_buffer_capacity);
            }
        }
        let res = err_buffer.into_result().unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::Native("HandleError: could not free handle".into()));
    }

    #[rstest]
    #[case(Substance::from(Pure::Water).into_with_default_backend())]
    #[case(Substance::from(Pure::Water).into_with_backend(BaseBackend::If97))]
    #[case(Substance::from(IncompPure::Water).into_with_default_backend())]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend())]
    #[case(
        Substance::from(BinaryMixKind::MPG.with_fraction(0.4).unwrap()).into_with_default_backend()
    )]
    #[case(
        Substance::from(
            CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap()
        )
        .into_with_default_backend()
    )]
    fn try_from_substance_with_backend(#[case] value: SubstanceWithBackend) {
        // When
        let res = AbstractState::try_from(value);

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    #[case(Substance::from(Pure::Water).into_with_default_backend())]
    #[case(Substance::from(Pure::Water).into_with_backend(BaseBackend::If97))]
    #[case(Substance::from(IncompPure::Water).into_with_default_backend())]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend())]
    #[case(
        Substance::from(BinaryMixKind::MPG.with_fraction(0.4).unwrap()).into_with_default_backend()
    )]
    #[case(
        Substance::from(
            CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap()
        )
        .into_with_default_backend()
    )]
    fn try_from_substance_with_backend_ref(#[case] value: SubstanceWithBackend) {
        // When
        let res = AbstractState::try_from(&value);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn try_from_substance_with_invalid_backend() {
        // Given
        let value = Substance::from(Pure::R32).into_with_backend(BaseBackend::If97);

        // When
        let res = AbstractState::try_from(value);

        // Then
        assert!(res.is_err());
    }

    #[test]
    fn try_from_substance_with_invalid_backend_ref() {
        // Given
        let value = Substance::from(Pure::R32).into_with_backend(BaseBackend::If97);

        // When
        let res = AbstractState::try_from(&value);

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    #[case(
        || CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(),
        "Water,Ethanol",
        &[0.8, 0.2]
    )]
    #[case(
        || CustomMix::mole_based([
            (Pure::Methanol, 0.1),
            (Pure::Ethanol, 0.1),
            (Pure::Water, 0.8),
        ])
        .unwrap(),
        "Water,Ethanol,Methanol",
        &[0.8, 0.1, 0.1]
    )]
    #[case(
        || CustomMix::mass_based([(Pure::R125, 0.5), (Pure::R32, 0.5)]).unwrap(),
        "R32,R125",
        &[0.697_614_699_375_862_4, 0.302_385_300_624_137_54]
    )]
    fn try_from_custom_mix_component_order(
        #[case] make_mix: fn() -> CustomMix,
        #[case] expected_names: &str,
        #[case] expected_fractions: &[f64],
    ) {
        // Given
        const ITERATIONS: usize = 16;

        for _ in 0..ITERATIONS {
            let value = Substance::from(make_mix()).into_with_default_backend();

            // When
            let sut = AbstractState::try_from(&value).unwrap();
            let mut names = StringBuffer::default();
            let mut err_buffer = ErrorBuffer::default();
            let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
            sut.with_coolprop(|coolprop| unsafe {
                coolprop.AbstractState_fluid_names(
                    sut.handle,
                    names.as_mut_ptr(),
                    err_code,
                    err_message,
                    err_buffer_capacity,
                );
            });
            err_buffer.into_result().unwrap();
            let actual_names: String = names.into();

            let mut actual_fractions = vec![0.0; expected_fractions.len()];
            let mut count: c_long = 0;
            let mut err_buffer = ErrorBuffer::default();
            let (err_code, err_message, err_buffer_capacity) = err_buffer.as_mut_parts();
            sut.with_coolprop(|coolprop| unsafe {
                coolprop.AbstractState_get_mole_fractions(
                    sut.handle,
                    actual_fractions.as_mut_ptr(),
                    c_long::try_from(actual_fractions.len()).unwrap(),
                    &raw mut count,
                    err_code,
                    err_message,
                    err_buffer_capacity,
                );
            });
            err_buffer.into_result().unwrap();

            // Then
            assert_eq!(actual_names, expected_names);
            assert_eq!(count, c_long::try_from(expected_fractions.len()).unwrap());
            for (actual, &expected) in actual_fractions.into_iter().zip(expected_fractions) {
                assert_relative_eq!(actual, expected);
            }
        }
    }
}
