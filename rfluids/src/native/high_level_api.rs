// cSpell:disable

use coolprop_sys::{COOLPROP, ExclusiveAccess, bindings};

use super::{
    CoolPropError, Result,
    common::{c_string_trimmed, check_finite, factory_requires_exclusive, get_error},
};
use crate::io::Phase;

/// `CoolProp` thread safe high-level API.
pub struct CoolProp;

impl CoolProp {
    /// Returns a value that depends on the thermodynamic state of the fluid.
    ///
    /// # Arguments
    ///
    /// - `output_key` -- key of the output _(raw [`&str`](str) or
    ///   [`FluidParam`](crate::io::FluidParam))_
    /// - `input1_key` -- key of the first input property _(raw [`&str`](str) or
    ///   [`FluidParam`](crate::io::FluidParam))_
    /// - `input1_value` -- value of the first input property **\[SI units\]**
    /// - `input2_key` -- key of the second input property _(raw [`&str`](str) or
    ///   [`FluidParam`](crate::io::FluidParam))_
    /// - `input2_value` -- value of the second input property **\[SI units\]**
    /// - `substance_name` -- name of the substance _(raw [`&str`](str) or
    ///   [`SubstanceWithBackend::name`](crate::substance::SubstanceWithBackend::name))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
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
    /// let res = CoolProp::props_si("C", "P", 101_325.0, "Q", 1.0, "Water")?;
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
    /// let res = CoolProp::props_si("V", "P", 100e3, "T", 253.15, "INCOMP::MPG-60%")?;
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
    /// let res = CoolProp::props_si("D", "P", 200e3, "T", 277.15, "HEOS::Water[0.8]&Ethanol[0.2]")?;
    /// assert_relative_eq!(res, 944.757_029_911_081_5, max_relative = 1e-6);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`PropsSI` Function](https://coolprop.org/coolprop/HighLevelAPI.html#propssi-function)
    /// - [`PropsSI` Inputs/Outputs](https://coolprop.org/coolprop/HighLevelAPI.html#parameter-table)
    /// - [Pure and Pseudo-Pure Substances](https://coolprop.org/fluid_properties/PurePseudoPure.html)
    /// - [Incompressible Substances](https://coolprop.org/fluid_properties/Incompressibles.html)
    /// - [Predefined Mixtures](https://coolprop.org/coolprop/HighLevelAPI.html#predefined-mixtures)
    /// - [`FluidParam`](crate::io::FluidParam)
    /// - [`Substance`](crate::substance::Substance)
    /// - [`Backend`](crate::fluid::backend::Backend)
    /// - [`SubstanceWithBackend`](crate::substance::SubstanceWithBackend)
    pub fn props_si(
        output_key: impl AsRef<str>,
        input1_key: impl AsRef<str>,
        input1_value: f64,
        input2_key: impl AsRef<str>,
        input2_value: f64,
        substance_name: impl AsRef<str>,
    ) -> Result<f64> {
        let substance_name = substance_name.as_ref().trim();
        let exclusive = requires_exclusive(substance_name);
        let output_key = c_string_trimmed("output_key", output_key)?;
        let input1_key = c_string_trimmed("input1_key", input1_key)?;
        check_finite("input1_value", input1_value)?;
        let input2_key = c_string_trimmed("input2_key", input2_key)?;
        check_finite("input2_value", input2_value)?;
        let substance_name = c_string_trimmed("substance_name", substance_name)?;
        let call = |coolprop: &bindings::CoolProp| unsafe {
            coolprop.PropsSI(
                output_key.as_ptr(),
                input1_key.as_ptr(),
                input1_value,
                input2_key.as_ptr(),
                input2_value,
                substance_name.as_ptr(),
            )
        };
        if exclusive { call_exclusive(call) } else { call_shared_with_retry(call) }
    }

    /// Returns a value that depends on the thermodynamic state of humid air.
    ///
    /// # Arguments
    ///
    /// - `output_key` -- key of the output _(raw [`&str`](str) or
    ///   [`HumidAirParam`](crate::io::HumidAirParam))_
    /// - `input1_key` -- key of the first input property _(raw [`&str`](str) or
    ///   [`HumidAirParam`](crate::io::HumidAirParam))_
    /// - `input1_value` -- value of the first input property **\[SI units\]**
    /// - `input2_key` -- key of the second input property _(raw [`&str`](str) or
    ///   [`HumidAirParam`](crate::io::HumidAirParam))_
    /// - `input2_value` -- value of the second input property **\[SI units\]**
    /// - `input3_key` -- key of the third input property _(raw [`&str`](str) or
    ///   [`HumidAirParam`](crate::io::HumidAirParam))_
    /// - `input3_value` -- value of the third input property **\[SI units\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// To calculate the wet bulb temperature **\[K\]** of humid air
    /// at _100 kPa_, _30 °C_ and _50 %_ relative humidity:
    ///
    /// ```
    /// use approx::assert_relative_eq;
    /// use rfluids::prelude::*;
    ///
    /// let res = CoolProp::ha_props_si("B", "P", 100e3, "T", 303.15, "R", 0.5)?;
    /// assert_relative_eq!(res, 295.120_036_536_265_6, max_relative = 1e-6);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`HAPropsSI` Function](https://coolprop.org/fluid_properties/HumidAir.html)
    /// - [`HAPropsSI` Inputs/Outputs](https://coolprop.org/fluid_properties/HumidAir.html#table-of-inputs-outputs-to-hapropssi)
    /// - [`HumidAirParam`](crate::io::HumidAirParam)
    pub fn ha_props_si(
        output_key: impl AsRef<str>,
        input1_key: impl AsRef<str>,
        input1_value: f64,
        input2_key: impl AsRef<str>,
        input2_value: f64,
        input3_key: impl AsRef<str>,
        input3_value: f64,
    ) -> Result<f64> {
        let output_key = c_string_trimmed("output_key", output_key)?;
        let input1_key = c_string_trimmed("input1_key", input1_key)?;
        check_finite("input1_value", input1_value)?;
        let input2_key = c_string_trimmed("input2_key", input2_key)?;
        check_finite("input2_value", input2_value)?;
        let input3_key = c_string_trimmed("input3_key", input3_key)?;
        check_finite("input3_value", input3_value)?;
        call_shared_with_retry(|coolprop| unsafe {
            coolprop.HAPropsSI(
                output_key.as_ptr(),
                input1_key.as_ptr(),
                input1_value,
                input2_key.as_ptr(),
                input2_value,
                input3_key.as_ptr(),
                input3_value,
            )
        })
    }

    /// Returns a value that doesn't depend on the thermodynamic state of the fluid
    /// _(trivial output)_.
    ///
    /// # Arguments
    ///
    /// - `output_key` -- key of the _trivial_ output _(raw [`&str`](str) or
    ///   [`FluidTrivialParam`](crate::io::FluidTrivialParam))_
    /// - `substance_name` -- name of the substance _(raw [`&str`](str) or
    ///   [`SubstanceWithBackend::name`](crate::substance::SubstanceWithBackend::name))_
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// Water critical point temperature **\[K\]**:
    ///
    /// ```
    /// use approx::assert_relative_eq;
    /// use rfluids::prelude::*;
    ///
    /// let res = CoolProp::props1_si("Tcrit", "Water")?;
    /// assert_relative_eq!(res, 647.096, max_relative = 1e-6);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// R32 100-year global warming potential **\[dimensionless\]**:
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let res = CoolProp::props1_si("GWP100", "R32")?;
    /// assert_eq!(res, 675.0);
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Props1SI` Function](https://coolprop.org/coolprop/HighLevelAPI.html#trivial-inputs)
    /// - [`Props1SI` Outputs](https://coolprop.org/coolprop/HighLevelAPI.html#parameter-table)
    /// - [`FluidTrivialParam`](crate::io::FluidTrivialParam)
    /// - [`Substance`](crate::substance::Substance)
    /// - [`Backend`](crate::fluid::backend::Backend)
    /// - [`SubstanceWithBackend`](crate::substance::SubstanceWithBackend)
    pub fn props1_si(output_key: impl AsRef<str>, substance_name: impl AsRef<str>) -> Result<f64> {
        let substance_name = substance_name.as_ref().trim();
        let exclusive = requires_exclusive(substance_name);
        let output_key = c_string_trimmed("output_key", output_key)?;
        let substance_name = c_string_trimmed("substance_name", substance_name)?;
        let call = |coolprop: &bindings::CoolProp| unsafe {
            coolprop.Props1SI(substance_name.as_ptr(), output_key.as_ptr())
        };
        if exclusive { call_exclusive(call) } else { call_shared_with_retry(call) }
    }

    /// Returns a phase state as a raw [`String`] depending on the thermodynamic state of the fluid.
    ///
    /// # Arguments
    ///
    /// - `input1_key` -- key of the first input property _(raw [`&str`](str) or
    ///   [`FluidParam`](crate::io::FluidParam))_
    /// - `input1_value` -- value of the first input property **\[SI units\]**
    /// - `input2_key` -- key of the second input property _(raw [`&str`](str) or
    ///   [`FluidParam`](crate::io::FluidParam))_
    /// - `input2_value` -- value of the second input property **\[SI units\]**
    /// - `substance_name` -- name of the substance _(raw [`&str`](str) or
    ///   [`SubstanceWithBackend::name`](crate::substance::SubstanceWithBackend::name))_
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
    /// let res = CoolProp::phase_si("P", 101_325.0, "T", 293.15, "Water")?;
    /// assert_eq!(res, "liquid");
    ///
    /// let res = CoolProp::phase_si("P", 101_325.0, "Q", 1.0, "Water")?;
    /// assert_eq!(res, "twophase");
    ///
    /// let res = CoolProp::phase_si("P", 101_325.0, "T", 373.15, "Water")?;
    /// assert_eq!(res, "gas");
    /// # Ok::<(), rfluids::native::CoolPropError>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`PhaseSI` Function](https://coolprop.org/coolprop/HighLevelAPI.html#phasesi-function)
    /// - [`PhaseSI` Inputs/Outputs](https://coolprop.org/coolprop/HighLevelAPI.html#parameter-table)
    /// - [Pure and Pseudo-Pure Substances](https://coolprop.org/fluid_properties/PurePseudoPure.html)
    /// - [Predefined Mixtures](https://coolprop.org/coolprop/HighLevelAPI.html#predefined-mixtures)
    /// - [`FluidParam`](crate::io::FluidParam)
    /// - [`Substance`](crate::substance::Substance)
    /// - [`Backend`](crate::fluid::backend::Backend)
    /// - [`SubstanceWithBackend`](crate::substance::SubstanceWithBackend)
    /// - [`Phase`]
    pub fn phase_si(
        input1_key: impl AsRef<str>,
        input1_value: f64,
        input2_key: impl AsRef<str>,
        input2_value: f64,
        substance_name: impl AsRef<str>,
    ) -> Result<String> {
        // Emulate `PhaseSI` call since its handle is broken: it always returns 1 status code
        // and writes errors to the output buffer without a way to detect them
        let value = Self::props_si(
            "Phase",
            input1_key,
            input1_value,
            input2_key,
            input2_value,
            substance_name,
        )?;
        let res = Phase::try_from(value).unwrap_or(Phase::Unknown).as_ref().replace("phase_", "");
        Ok(res)
    }
}

fn call_exclusive(call: impl FnOnce(&bindings::CoolProp) -> f64) -> Result<f64> {
    let coolprop = COOLPROP.exclusive_access();
    let _stale_error = get_error(&coolprop);
    res(call(&coolprop), &coolprop)
}

fn call_shared_with_retry(call: impl Fn(&bindings::CoolProp) -> f64) -> Result<f64> {
    let value = {
        let coolprop = COOLPROP.shared_access();
        call(&coolprop)
    };
    if value.is_finite() {
        return Ok(value);
    }
    let coolprop = COOLPROP.exclusive_access();
    let _stale_error = get_error(&coolprop);
    res(call(&coolprop), &coolprop)
}

fn requires_exclusive(substance_name: &str) -> bool {
    let substance_name = substance_name.trim();
    if starts_with_ignore_ascii_case(substance_name, "REFPROP") {
        return true;
    }
    let Some((backend, _composition)) = substance_name.split_once("::") else {
        return false;
    };
    factory_requires_exclusive(backend)
}

fn starts_with_ignore_ascii_case(value: &str, prefix: &str) -> bool {
    value.get(..prefix.len()).is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

fn res(value: f64, coolprop: &ExclusiveAccess<'_>) -> Result<f64> {
    if !value.is_finite() {
        return Err(get_error(coolprop).unwrap_or(CoolPropError::NonFiniteOutput));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use std::{sync::Barrier, thread};

    use rayon::prelude::*;
    use rstest::*;

    use super::*;
    use crate::{native::CoolPropError, test::assert_relative_eq};

    #[test]
    fn props_si_thread_safety() {
        // Given
        let substance = "Water";
        let pressures = (101_000..101_500).collect::<Vec<_>>();
        let quality = 0.0;
        let expected = pressures
            .iter()
            .map(|&pressure| {
                CoolProp::props_si("T", "P", pressure.into(), "Q", quality, substance)
                    .expect("sequential `PropsSI` call should succeed")
            })
            .collect::<Vec<_>>();

        // When
        let actual = pressures
            .into_par_iter()
            .map(move |pressure| {
                CoolProp::props_si("T", "P", pressure.into(), "Q", quality, substance)
                    .expect("parallel `PropsSI` call should succeed")
            })
            .collect::<Vec<_>>();

        // Then
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert_relative_eq!(actual, expected);
        }
    }

    #[test]
    fn props_si_water_density_in_standard_conditions() {
        // Given
        let substance = "Water";
        let pressure = 101_325.0;
        let temperature = 293.15;

        // When
        let res = CoolProp::props_si("D", "P", pressure, "T", temperature, substance).unwrap();

        // Then
        assert_relative_eq!(res, 998.207_150_467_928_4);
    }

    #[test]
    fn props_si_invalid_input() {
        // Given
        let substance = "Water";
        let pressure = 101_325.0;
        let negative_quality = -1.0;

        // When
        let res =
            CoolProp::props_si("D", "P", pressure, "Q", negative_quality, substance).unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "Input vapor quality [Q] must be between 0 and 1 : \
                PropsSI(\"D\",\"P\",101325,\"Q\",-1,\"Water\")"
                    .into()
            )
        );
    }

    #[test]
    fn props_si_unknown_backend() {
        // Given
        let backend = "DefinitelyMissingBackend";
        let substance_name = "DefinitelyMissingBackend::Water";

        // When
        let res = CoolProp::props_si("D", "P", 101_325.0, "T", 293.15, substance_name).unwrap_err();

        // Then
        assert!(res.to_string().contains(backend));
    }

    #[test]
    fn props_si_interior_nul_output_key() {
        // When
        let res = CoolProp::props_si("D\0", "P", 101_325.0, "T", 293.15, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "output_key", pos: 1 });
    }

    #[test]
    fn props_si_interior_nul_input1_key() {
        // When
        let res = CoolProp::props_si("D", "P\0", 101_325.0, "T", 293.15, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "input1_key", pos: 1 });
    }

    #[test]
    fn props_si_interior_nul_input2_key() {
        // When
        let res = CoolProp::props_si("D", "P", 101_325.0, "T\0", 293.15, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "input2_key", pos: 1 });
    }

    #[test]
    fn props_si_interior_nul_substance_name() {
        // When
        let res = CoolProp::props_si("D", "P", 101_325.0, "T", 293.15, "Water\0").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "substance_name", pos: 5 });
    }

    #[rstest]
    fn props_si_non_finite_input1_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::props_si("D", "P", value, "T", 293.15, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input1_value" });
        assert_eq!(res.to_string(), "input `input1_value` must be finite");
    }

    #[rstest]
    fn props_si_non_finite_input2_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::props_si("D", "P", 101_325.0, "T", value, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input2_value" });
    }

    #[test]
    fn ha_props_si_thread_safety() {
        // Given
        let pressures = (101_000..101_500).collect::<Vec<_>>();
        let temperature = 293.15;
        let rel_humidity = 0.5;
        let expected = pressures
            .iter()
            .map(|&pressure| {
                CoolProp::ha_props_si(
                    "W",
                    "P",
                    pressure.into(),
                    "T",
                    temperature,
                    "R",
                    rel_humidity,
                )
                .expect("sequential `HAPropsSI` call should succeed")
            })
            .collect::<Vec<_>>();

        // When
        let actual = pressures
            .into_par_iter()
            .map(move |pressure| {
                CoolProp::ha_props_si(
                    "W",
                    "P",
                    pressure.into(),
                    "T",
                    temperature,
                    "R",
                    rel_humidity,
                )
                .expect("parallel `HAPropsSI` call should succeed")
            })
            .collect::<Vec<_>>();

        // Then
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert_relative_eq!(actual, expected);
        }
    }

    #[test]
    fn ha_props_si_humid_air_humidity_in_standard_conditions() {
        // Given
        let pressure = 101_325.0;
        let temperature = 293.15;
        let rel_humidity = 0.5;

        // When
        let res =
            CoolProp::ha_props_si("W", "P", pressure, "T", temperature, "R", rel_humidity).unwrap();

        // Then
        assert_relative_eq!(res, 7.293_697_701_992_549e-3);
    }

    #[test]
    fn ha_props_si_invalid_input() {
        // Given
        let pressure = 101_325.0;
        let temperature = 293.15;
        let negative_rel_humidity = -0.5;

        // When
        let res =
            CoolProp::ha_props_si("W", "P", pressure, "T", temperature, "R", negative_rel_humidity)
                .unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "The input for key (7) with value (-0.5) \
                is outside the range of validity: (0) to (1)"
                    .into()
            )
        );
    }

    #[test]
    fn ha_props_si_interior_nul_output_key() {
        // When
        let res = CoolProp::ha_props_si("W\0", "P", 101_325.0, "T", 293.15, "R", 0.5).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "output_key", pos: 1 });
    }

    #[test]
    fn ha_props_si_interior_nul_input1_key() {
        // When
        let res = CoolProp::ha_props_si("W", "P\0", 101_325.0, "T", 293.15, "R", 0.5).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "input1_key", pos: 1 });
    }

    #[test]
    fn ha_props_si_interior_nul_input2_key() {
        // When
        let res = CoolProp::ha_props_si("W", "P", 101_325.0, "T\0", 293.15, "R", 0.5).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "input2_key", pos: 1 });
    }

    #[test]
    fn ha_props_si_interior_nul_input3_key() {
        // When
        let res = CoolProp::ha_props_si("W", "P", 101_325.0, "T", 293.15, "R\0", 0.5).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "input3_key", pos: 1 });
    }

    #[rstest]
    fn ha_props_si_non_finite_input1_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::ha_props_si("W", "P", value, "T", 293.15, "R", 0.5).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input1_value" });
    }

    #[rstest]
    fn ha_props_si_non_finite_input2_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::ha_props_si("W", "P", 101_325.0, "T", value, "R", 0.5).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input2_value" });
    }

    #[rstest]
    fn ha_props_si_non_finite_input3_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::ha_props_si("W", "P", 101_325.0, "T", 293.15, "R", value).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input3_value" });
    }

    #[test]
    fn props1_si_valid_input() {
        // Given
        let substance = "Water";
        let key = "Tcrit";

        // When
        let res = CoolProp::props1_si(key, substance).unwrap();

        // Then
        assert_relative_eq!(res, 647.096);
    }

    #[test]
    fn props1_si_thread_safety() {
        // Given
        const THREADS: usize = 8;
        const CALLS_PER_THREAD: usize = 64;
        let barrier = Barrier::new(THREADS);
        let expected = CoolProp::props1_si("Tcrit", "Water")
            .expect("sequential `Props1SI` call should succeed");

        // When
        let actual = thread::scope(|scope| {
            let threads = (0..THREADS)
                .map(|_| {
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        (0..CALLS_PER_THREAD)
                            .map(|_| {
                                CoolProp::props1_si("Tcrit", "Water")
                                    .expect("parallel `Props1SI` call should succeed")
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect::<Vec<_>>();
            threads
                .into_iter()
                .flat_map(|thread| thread.join().expect("calculation thread should not panic"))
                .collect::<Vec<_>>()
        });

        // Then
        assert_eq!(actual.len(), THREADS * CALLS_PER_THREAD);
        for actual in actual {
            assert_relative_eq!(actual, expected);
        }
    }

    #[test]
    fn props1_si_invalid_input() {
        // Given
        let substance = "Water";
        let non_trivial_key = "T";

        // When
        let res = CoolProp::props1_si(non_trivial_key, substance).unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "Unable to use input parameter [T] in Props1SI for fluid Water; \
                error was Input pair variable is invalid and output(s) are non-trivial; \
                cannot do state update : PropsSI(\"T\",\"\",0,\"\",0,\"Water\")"
                    .into()
            )
        );
    }

    #[test]
    fn props1_si_unknown_backend() {
        // Given
        let backend = "DefinitelyMissingBackend";
        let substance_name = "DefinitelyMissingBackend::Water";

        // When
        let res = CoolProp::props1_si("Tcrit", substance_name).unwrap_err();

        // Then
        assert!(res.to_string().contains(backend));
    }

    #[test]
    fn props1_si_interior_nul_output_key() {
        // When
        let res = CoolProp::props1_si("Tcrit\0", "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "output_key", pos: 5 });
    }

    #[test]
    fn props1_si_interior_nul_substance_name() {
        // When
        let res = CoolProp::props1_si("Tcrit", "Water\0").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::InteriorNul { arg: "substance_name", pos: 5 });
    }

    #[test]
    fn phase_si_thread_safety() {
        // Given
        let substance = "Water";
        let pressures = (101_000..101_500).collect::<Vec<_>>();
        let quality = 0.0;
        let expected = pressures
            .iter()
            .map(|&pressure| {
                CoolProp::phase_si("P", pressure.into(), "Q", quality, substance)
                    .expect("sequential `PhaseSI` call should succeed")
            })
            .collect::<Vec<_>>();

        // When
        let actual = pressures
            .into_par_iter()
            .map(move |pressure| {
                CoolProp::phase_si("P", pressure.into(), "Q", quality, substance)
                    .expect("parallel `PhaseSI` call should succeed")
            })
            .collect::<Vec<_>>();

        // Then
        assert_eq!(actual, expected);
    }

    #[test]
    fn phase_si_water_in_standard_conditions() {
        // Given
        let substance = "Water";
        let pressure = 101_325.0;
        let temperature = 293.15;

        // When
        let res = CoolProp::phase_si("P", pressure, "T", temperature, substance).unwrap();

        // Then
        assert_eq!(res, "liquid");
    }

    #[test]
    fn phase_si_two_phase() {
        // Given
        let substance = "Water";
        let pressure = 101_325.0;
        let quality = 0.5;

        // When
        let res = CoolProp::phase_si("P", pressure, "Q", quality, substance).unwrap();

        // Then
        assert_eq!(res, "twophase");
    }

    #[test]
    fn phase_si_invalid_input() {
        // Given
        let substance = "Water";
        let pressure = 101_325.0;
        let negative_quality = -1.0;

        // When
        let res = CoolProp::phase_si("P", pressure, "Q", negative_quality, substance).unwrap_err();

        // Then
        assert_eq!(
            res,
            CoolPropError::Native(
                "Input vapor quality [Q] must be between 0 and 1 : \
                PropsSI(\"Phase\",\"P\",101325,\"Q\",-1,\"Water\")"
                    .into()
            )
        );
    }

    #[rstest]
    fn phase_si_non_finite_input1_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::phase_si("P", value, "T", 293.15, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input1_value" });
    }

    #[rstest]
    fn phase_si_non_finite_input2_value(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // When
        let res = CoolProp::phase_si("P", 101_325.0, "T", value, "Water").unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteInput { arg: "input2_value" });
    }

    #[test]
    fn props_si_error_thread_safety() {
        // Given
        const THREADS: usize = 16;
        let fluids =
            (0..THREADS).map(|index| format!("DefinitelyMissingFluid{index}")).collect::<Vec<_>>();
        let barrier = Barrier::new(THREADS);

        // When
        let errors = thread::scope(|scope| {
            let threads = fluids
                .into_iter()
                .map(|fluid| {
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        let error = CoolProp::props_si("D", "P", 101_325.0, "T", 293.15, &fluid)
                            .expect_err("unknown fluid should fail");
                        (fluid, error)
                    })
                })
                .collect::<Vec<_>>();
            threads
                .into_iter()
                .map(|thread| thread.join().expect("calculation thread should not panic"))
                .collect::<Vec<_>>()
        });

        // Then
        for (fluid, err) in errors {
            let msg = err.to_string();
            assert!(msg.contains(&fluid), "error for {fluid} was overwritten: {msg}");
        }
    }

    #[rstest]
    #[case("Water", false)]
    #[case(" HEOS::Water ", false)]
    #[case("incomp::MPG-40%", false)]
    #[case("IF97::Water", false)]
    #[case("SRK::Propane", false)]
    #[case("PR::Propane", false)]
    #[case("PCSAFT::METHANE", false)]
    #[case("VTPR::Propane", true)]
    #[case("REFPROP::Water", true)]
    #[case("refprop-Water", true)]
    #[case("REFPROP-MIX:R410A.MIX", true)]
    #[case("TTSE&HEOS::Water", true)]
    #[case("BICUBIC&HEOS::Water", true)]
    #[case("SVDSBTL&HEOS::Water", true)]
    #[case("svdsbtl&if97::Water", true)]
    #[case("SVDSBTL&REFPROP::Water", true)]
    #[case("UNKNOWN::Water", true)]
    fn requires_exclusive(#[case] substance_name: &str, #[case] expected: bool) {
        // When
        let res = super::requires_exclusive(substance_name);

        // Then
        assert_eq!(res, expected);
    }

    #[test]
    fn res_valid() {
        // Given
        let valid = 42.0;
        let coolprop = COOLPROP.exclusive_access();

        // When
        let res = res(valid, &coolprop);

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn res_invalid() {
        // Given
        let invalid = f64::NAN;
        let coolprop = COOLPROP.exclusive_access();
        let _stale_error = get_error(&coolprop);

        // When
        let res = res(invalid, &coolprop).unwrap_err();

        // Then
        assert_eq!(res, CoolPropError::NonFiniteOutput);
    }
}
