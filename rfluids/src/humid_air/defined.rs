// cSpell:disable

use std::marker::PhantomData;

use super::{
    HumidAir, OutputResult, StateResult,
    common::{cached_output, guard},
};
use crate::io::{HumidAirInput, HumidAirParam};

impl HumidAir {
    /// Absolute humidity **\[kg water/kg dry air\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn abs_humidity(&self) -> OutputResult<f64> {
        self.non_negative_output(HumidAirParam::W)
    }

    /// Mass density per unit of humid air =
    /// `1` / [`specific_volume`](crate::humid_air::HumidAir::specific_volume)
    /// **\[kg humid air/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn density(&self) -> OutputResult<f64> {
        self.specific_volume().map(|value| 1.0 / value)
    }

    /// Mass density per unit of dry air =
    /// `1` / [`specific_volume_da`](crate::humid_air::HumidAir::specific_volume_da)
    /// **\[kg dry air/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn density_da(&self) -> OutputResult<f64> {
        self.specific_volume_da().map(|value| 1.0 / value)
    }

    /// Compressibility factor **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn compressibility(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Z)
    }

    /// Thermal conductivity **\[W/m/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn conductivity(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Conductivity)
    }

    /// Dew-point temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn dew_temperature(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::TDew)
    }

    /// Dynamic viscosity **\[Pa·s\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn dynamic_viscosity(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::DynamicViscosity)
    }

    /// Specific enthalpy per unit of humid air **\[J/kg humid air\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn enthalpy(&self) -> OutputResult<f64> {
        self.output(HumidAirParam::Hha)
    }

    /// Specific enthalpy per unit of dry air **\[J/kg dry air\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn enthalpy_da(&self) -> OutputResult<f64> {
        self.output(HumidAirParam::Hda)
    }

    /// Specific entropy per unit of humid air **\[J/kg humid air/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn entropy(&self) -> OutputResult<f64> {
        self.output(HumidAirParam::Sha)
    }

    /// Specific entropy per unit of dry air **\[J/kg dry air/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn entropy_da(&self) -> OutputResult<f64> {
        self.output(HumidAirParam::Sda)
    }

    /// Pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn pressure(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::P)
    }

    /// Relative humidity **\[dimensionless, from 0 to 1\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn rel_humidity(&self) -> OutputResult<f64> {
        let key = HumidAirParam::R;
        self.output(key).and_then(|value| guard(key, value, |x| (0.0..=1.0).contains(&x)))
    }

    /// Specific heat at constant pressure per unit of humid air **\[J/kg humid air/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn specific_heat(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Cpha)
    }

    /// Specific heat at constant pressure per unit of dry air **\[J/kg dry air/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn specific_heat_da(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Cpda)
    }

    /// Specific heat at constant volume per unit of humid air **\[J/kg humid air/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn specific_heat_const_volume(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Cvha)
    }

    /// Specific heat at constant volume per unit of dry air **\[J/kg dry air/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn specific_heat_const_volume_da(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Cvda)
    }

    /// Specific volume per unit of humid air **\[m³/kg humid air\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn specific_volume(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Vha)
    }

    /// Specific volume per unit of dry air **\[m³/kg dry air\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn specific_volume_da(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::Vda)
    }

    /// Dry-bulb temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn temperature(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::T)
    }

    /// Water mole fraction **\[mol water/mol humid air\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn water_mole_fraction(&self) -> OutputResult<f64> {
        self.non_negative_output(HumidAirParam::PsiW)
    }

    /// Partial pressure of water vapor **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn water_partial_pressure(&self) -> OutputResult<f64> {
        self.non_negative_output(HumidAirParam::Pw)
    }

    /// Wet-bulb temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirOutputError`](crate::humid_air::HumidAirOutputError)
    /// if the property is not available or calculation fails.
    pub fn wet_bulb_temperature(&self) -> OutputResult<f64> {
        self.positive_output(HumidAirParam::TWetBulb)
    }

    /// Updates the thermodynamic state in place and returns a mutable reference to itself.
    ///
    /// If validation fails, the previous state and cached outputs remain unchanged.
    ///
    /// # Arguments
    ///
    /// - `input1` -- first input property
    /// - `input2` -- second input property
    /// - `input3` -- third input property
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirStateError`](crate::humid_air::HumidAirStateError)
    /// for invalid/unsupported inputs or invalid state.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::{humid_air::StateResult, prelude::*};
    ///
    /// // After creation, the `HumidAir` instance has `Undefined` state variant
    /// let humid_air: HumidAir<Undefined> = HumidAir::new();
    ///
    /// // Calling `in_state` will move the initial value and
    /// // perform conversion between `Undefined` and `Defined` state variants
    /// // (since `Defined` is the default state variant, it can be omitted)
    /// let mut humid_air: HumidAir = humid_air.in_state(
    ///     HumidAirInput::altitude(0.0)?,
    ///     HumidAirInput::temperature(293.15),
    ///     HumidAirInput::rel_humidity(0.5),
    /// )?;
    ///
    /// // The `HumidAir` instance now has `Defined` state variant
    /// // and its thermodynamic state can be updated in place by calling `update`
    /// // (which returns a mutable reference to the instance)
    /// let same_humid_air_in_new_state: StateResult<&mut HumidAir> = humid_air.update(
    ///     HumidAirInput::pressure(202_650.0),
    ///     HumidAirInput::temperature(313.15),
    ///     HumidAirInput::rel_humidity(0.75),
    /// );
    /// assert!(same_humid_air_in_new_state.is_ok());
    ///
    /// // Calling `in_state` on `HumidAir<Defined>` will return
    /// // a new instance in the specified thermodynamic state
    /// let new_humid_air: StateResult<HumidAir> = humid_air.in_state(
    ///     HumidAirInput::pressure(405_300.0),
    ///     HumidAirInput::temperature(353.15),
    ///     HumidAirInput::rel_humidity(1.0),
    /// );
    /// assert!(new_humid_air.is_ok());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`HumidAir::in_state`](crate::humid_air::HumidAir::in_state)
    pub fn update(
        &mut self,
        input1: HumidAirInput,
        input2: HumidAirInput,
        input3: HumidAirInput,
    ) -> StateResult<&mut Self> {
        self.inner_update(input1, input2, input3)?;
        Ok(self)
    }

    /// Returns a new instance in the specified thermodynamic state.
    ///
    /// # Arguments
    ///
    /// - `input1` -- first input property
    /// - `input2` -- second input property
    /// - `input3` -- third input property
    ///
    /// # Errors
    ///
    /// Returns a [`HumidAirStateError`](crate::humid_air::HumidAirStateError)
    /// for invalid/unsupported inputs or invalid state.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::{humid_air::StateResult, prelude::*};
    ///
    /// // After creation, the `HumidAir` instance has `Undefined` state variant
    /// let humid_air: HumidAir<Undefined> = HumidAir::new();
    ///
    /// // Calling `in_state` will move the initial value and
    /// // perform conversion between `Undefined` and `Defined` state variants
    /// // (since `Defined` is the default state variant, it can be omitted)
    /// let mut humid_air: HumidAir = humid_air.in_state(
    ///     HumidAirInput::altitude(0.0)?,
    ///     HumidAirInput::temperature(293.15),
    ///     HumidAirInput::rel_humidity(0.5),
    /// )?;
    ///
    /// // The `HumidAir` instance now has `Defined` state variant
    /// // and its thermodynamic state can be updated in place by calling `update`
    /// // (which returns a mutable reference to the instance)
    /// let same_humid_air_in_new_state: StateResult<&mut HumidAir> = humid_air.update(
    ///     HumidAirInput::pressure(202_650.0),
    ///     HumidAirInput::temperature(313.15),
    ///     HumidAirInput::rel_humidity(0.75),
    /// );
    /// assert!(same_humid_air_in_new_state.is_ok());
    ///
    /// // Calling `in_state` on `HumidAir<Defined>` will return
    /// // a new instance in the specified thermodynamic state
    /// let new_humid_air: StateResult<HumidAir> = humid_air.in_state(
    ///     HumidAirInput::pressure(405_300.0),
    ///     HumidAirInput::temperature(353.15),
    ///     HumidAirInput::rel_humidity(1.0),
    /// );
    /// assert!(new_humid_air.is_ok());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`HumidAir::update`](crate::humid_air::HumidAir::update)
    pub fn in_state(
        &self,
        input1: HumidAirInput,
        input2: HumidAirInput,
        input3: HumidAirInput,
    ) -> StateResult<Self> {
        HumidAir::new().in_state(input1, input2, input3)
    }

    fn positive_output(&self, key: HumidAirParam) -> OutputResult<f64> {
        self.output(key).and_then(|value| guard(key, value, |x| x > 0.0))
    }

    fn non_negative_output(&self, key: HumidAirParam) -> OutputResult<f64> {
        self.output(key).and_then(|value| guard(key, value, |x| x >= 0.0))
    }

    fn output(&self, key: HumidAirParam) -> OutputResult<f64> {
        cached_output(&self.outputs, key, self.update_request.unwrap())
            .and_then(|value| guard(key, value, f64::is_finite))
    }
}

impl Clone for HumidAir {
    fn clone(&self) -> Self {
        Self {
            update_request: self.update_request,
            outputs: self.outputs.clone(),
            state: PhantomData,
        }
    }
}

impl PartialEq for HumidAir {
    fn eq(&self, other: &Self) -> bool {
        self.update_request == other.update_request
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::Barrier, thread};

    use rstest::*;

    use super::*;
    use crate::{
        humid_air::HumidAirStateError,
        test::{SutFactory, assert_relative_eq, test_output},
    };

    struct Context {
        altitude: HumidAirInput,
        pressure: HumidAirInput,
        temperature: HumidAirInput,
        relative_humidity: HumidAirInput,
        valid: (HumidAirInput, HumidAirInput, HumidAirInput),
        high_pressure: (HumidAirInput, HumidAirInput, HumidAirInput),
        supersaturated: (HumidAirInput, HumidAirInput, HumidAirInput),
    }

    impl SutFactory<(HumidAirInput, HumidAirInput, HumidAirInput)> for Context {
        type Sut = HumidAir;

        fn sut(&self, payload: (HumidAirInput, HumidAirInput, HumidAirInput)) -> Self::Sut {
            HumidAir::new().in_state(payload.0, payload.1, payload.2).unwrap()
        }
    }

    #[fixture]
    fn ctx() -> Context {
        let altitude = HumidAirInput::altitude(0.0).unwrap();
        let pressure = HumidAirInput::pressure(101_325.0);
        let temperature = HumidAirInput::temperature(293.15);
        let relative_humidity = HumidAirInput::rel_humidity(0.5);
        Context {
            altitude,
            pressure,
            temperature,
            relative_humidity,
            valid: (altitude, temperature, relative_humidity),
            high_pressure: (HumidAirInput::pressure(9e6), temperature, relative_humidity),
            supersaturated: (pressure, temperature, HumidAirInput::abs_humidity(1.0)),
        }
    }

    test_output!(abs_humidity, valid: 7.293_697_701_992_549e-3);
    test_output!(density, valid: 1.199_359_276_772_349_3);
    test_output!(density_da, valid: 1.190_674_854_323_549_2);
    test_output!(compressibility, valid: 0.999_594_693_604_325_6);
    test_output!(conductivity, valid: 2.586_613_250_369_777_4e-2);
    test_output!(dew_temperature, valid: 282.424_425_814_578_2);
    test_output!(dynamic_viscosity, valid: 1.814_316_044_123_345e-5);
    test_output!(enthalpy, valid: 38_343.175_393_657_12);
    test_output!(enthalpy_da, valid: 38_622.838_923_912_93);
    test_output!(entropy, valid: 138.956_660_316_574_3);
    test_output!(entropy_da, valid: 139.970_168_190_601_87);
    test_output!(pressure, valid: 101_325.0);
    test_output!(rel_humidity, valid: 0.5, supersaturated: Err);
    test_output!(specific_heat, valid: 1_012.467_815_774_874_7);
    test_output!(specific_heat_da, valid: 1_019.852_449_956_133_3);
    test_output!(specific_heat_const_volume, valid: 722.687_189_706_325_1);
    test_output!(specific_heat_const_volume_da, valid: 727.958_251_601_145_5);
    test_output!(specific_volume, valid: 0.833_778_517_719_182_3);
    test_output!(specific_volume_da, valid: 0.839_859_846_177_841_6);
    test_output!(temperature, valid: 293.15);
    test_output!(water_mole_fraction, valid: 1.159_130_506_217_982_9e-2);
    test_output!(water_partial_pressure, valid: 1_174.488_985_425_371);
    test_output!(
        wet_bulb_temperature,
        valid: 286.926_468_858_340_74,
        high_pressure: Err,
        supersaturated: Err
    );

    #[rstest]
    fn update_valid_inputs(ctx: Context) {
        // Given
        let Context { pressure, temperature, relative_humidity, valid, .. } = ctx;
        let mut sut = ctx.sut(valid);

        // When
        let res = sut.update(pressure, temperature, relative_humidity);

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    fn update_same_inputs(ctx: Context) {
        // Given
        let Context { altitude, pressure, relative_humidity, valid, .. } = ctx;
        let mut sut = ctx.sut(valid);

        // When
        let res = sut.update(altitude, pressure, relative_humidity);

        // Then
        assert!(matches!(res, Err(HumidAirStateError::InvalidInputs(_, _, _))));
    }

    #[rstest]
    fn update_invalid_inputs(ctx: Context) {
        // Given
        let Context { temperature, relative_humidity, valid, .. } = ctx;
        let infinite_pressure = HumidAirInput::pressure(f64::INFINITY);
        let mut sut = ctx.sut(valid);

        // When
        let res = sut.update(infinite_pressure, temperature, relative_humidity);

        // Then
        assert_eq!(res, Err(HumidAirStateError::InvalidInputValue));
    }

    #[rstest]
    #[case(
        HumidAirInput::pressure(-1.0),
        HumidAirInput::temperature(-1.0),
        HumidAirInput::rel_humidity(1.5)
    )]
    #[case(
        HumidAirInput::enthalpy(1e9),
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::rel_humidity(2.0)
    )]
    #[case(
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::temperature(293.15),
        HumidAirInput::abs_humidity(-0.1)
    )]
    fn update_invalid_state(
        ctx: Context,
        #[case] input1: HumidAirInput,
        #[case] input2: HumidAirInput,
        #[case] input3: HumidAirInput,
    ) {
        // Given
        let Context { valid, .. } = ctx;
        let mut sut = ctx.sut(valid);

        // When
        let res = sut.update(input1, input2, input3);

        // Then
        assert!(matches!(res, Err(HumidAirStateError::UpdateFailed(_))));
    }

    #[rstest]
    fn update_invalid_state_previous_state(ctx: Context) {
        // Given
        let Context { valid, .. } = ctx;
        let mut sut = ctx.sut(valid);
        let expected_enthalpy = sut.enthalpy().unwrap();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(
            HumidAirInput::pressure(-1.0),
            HumidAirInput::temperature(-1.0),
            HumidAirInput::rel_humidity(1.5),
        );

        // Then
        assert!(matches!(res, Err(HumidAirStateError::UpdateFailed(_))));
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_eq!(sut.enthalpy(), Ok(expected_enthalpy));
    }

    #[rstest]
    #[case(
        HumidAirInput::temperature(293.15),
        HumidAirInput::rel_humidity(0.5),
        HumidAirInput::abs_humidity(0.007)
    )]
    #[case(
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::enthalpy_da(38_622.8),
        HumidAirInput::entropy_da(139.97)
    )]
    fn update_unsupported_inputs(
        ctx: Context,
        #[case] input1: HumidAirInput,
        #[case] input2: HumidAirInput,
        #[case] input3: HumidAirInput,
    ) {
        // Given
        let Context { valid, .. } = ctx;
        let mut sut = ctx.sut(valid);

        // When
        let res = sut.update(input1, input2, input3);

        // Then
        assert!(matches!(res, Err(HumidAirStateError::UpdateFailed(_))));
    }

    #[rstest]
    fn in_state_valid_inputs(ctx: Context) {
        // Given
        let Context { pressure, temperature, relative_humidity, valid, .. } = ctx;
        let sut = ctx.sut(valid);

        // When
        let res = sut.in_state(pressure, temperature, relative_humidity);

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    fn in_state_same_inputs(ctx: Context) {
        // Given
        let Context { altitude, pressure, relative_humidity, valid, .. } = ctx;
        let sut = ctx.sut(valid);

        // When
        let res = sut.in_state(altitude, pressure, relative_humidity);

        // Then
        assert!(matches!(res, Err(HumidAirStateError::InvalidInputs(_, _, _))));
    }

    #[rstest]
    fn in_state_invalid_inputs(ctx: Context) {
        // Given
        let Context { temperature, relative_humidity, valid, .. } = ctx;
        let infinite_pressure = HumidAirInput::pressure(f64::INFINITY);
        let sut = ctx.sut(valid);

        // When
        let res = sut.in_state(infinite_pressure, temperature, relative_humidity);

        // Then
        assert_eq!(res, Err(HumidAirStateError::InvalidInputValue));
    }

    #[rstest]
    #[case(
        HumidAirInput::pressure(-1.0),
        HumidAirInput::temperature(-1.0),
        HumidAirInput::rel_humidity(1.5)
    )]
    #[case(
        HumidAirInput::enthalpy(1e9),
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::rel_humidity(2.0)
    )]
    #[case(
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::temperature(293.15),
        HumidAirInput::abs_humidity(-0.1)
    )]
    fn in_state_invalid_state(
        ctx: Context,
        #[case] input1: HumidAirInput,
        #[case] input2: HumidAirInput,
        #[case] input3: HumidAirInput,
    ) {
        // Given
        let Context { valid, .. } = ctx;
        let sut = ctx.sut(valid);

        // When
        let res = sut.in_state(input1, input2, input3);

        // Then
        assert!(matches!(res, Err(HumidAirStateError::UpdateFailed(_))));
    }

    #[rstest]
    #[case(
        HumidAirInput::temperature(293.15),
        HumidAirInput::rel_humidity(0.5),
        HumidAirInput::abs_humidity(0.007)
    )]
    #[case(
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::enthalpy_da(38_622.8),
        HumidAirInput::entropy_da(139.97)
    )]
    fn in_state_unsupported_inputs(
        ctx: Context,
        #[case] input1: HumidAirInput,
        #[case] input2: HumidAirInput,
        #[case] input3: HumidAirInput,
    ) {
        // Given
        let Context { valid, .. } = ctx;
        let sut = ctx.sut(valid);

        // When
        let res = sut.in_state(input1, input2, input3);

        // Then
        assert!(matches!(res, Err(HumidAirStateError::UpdateFailed(_))));
    }

    #[rstest]
    fn clone(ctx: Context) {
        // Given
        let Context { valid, .. } = ctx;
        let sut = ctx.sut(valid);

        // When
        let clone = sut.clone();

        // Then
        assert_eq!(clone, sut);
        assert_eq!(clone.update_request, sut.update_request);
        assert_eq!(clone.outputs, sut.outputs);
    }

    #[rstest]
    fn eq_invariant_input_order(ctx: Context) {
        // Given
        let Context { altitude, pressure, temperature, relative_humidity, .. } = ctx;
        let reference = ctx.sut((altitude, temperature, relative_humidity));
        let permutations = [
            (pressure, temperature, relative_humidity),
            (pressure, relative_humidity, temperature),
            (temperature, pressure, relative_humidity),
            (temperature, relative_humidity, pressure),
            (relative_humidity, pressure, temperature),
            (relative_humidity, temperature, pressure),
            (temperature, altitude, relative_humidity),
            (relative_humidity, temperature, altitude),
        ];

        // When
        let instances: Vec<_> = permutations.into_iter().map(|inputs| ctx.sut(inputs)).collect();

        // Then
        for instance in instances {
            assert_eq!(instance, reference);
        }
    }

    #[rstest]
    fn eq_cached_outputs(ctx: Context) {
        // Given
        let Context { valid, .. } = ctx;
        let first = ctx.sut(valid);
        let second = ctx.sut(valid);

        // When
        let _ = first.enthalpy().unwrap();

        // Then
        assert_ne!(first.outputs, second.outputs);
        assert_eq!(first, second);
    }

    #[rstest]
    fn eq_different_input_keys(ctx: Context) {
        // Given
        let Context { pressure, temperature, valid, .. } = ctx;
        let first = ctx.sut(valid);
        let second = ctx.sut((
            pressure,
            temperature,
            HumidAirInput::abs_humidity(first.abs_humidity().unwrap()),
        ));

        // Then
        assert_ne!(first, second);
    }

    #[rstest]
    fn eq_different_input_values(ctx: Context) {
        // Given
        let Context { pressure, relative_humidity, valid, .. } = ctx;
        let first = ctx.sut(valid);
        let second = ctx.sut((pressure, HumidAirInput::temperature(303.15), relative_humidity));

        // Then
        assert_ne!(first, second);
    }

    #[rstest]
    fn output_cache(ctx: Context) {
        // Given
        let Context { valid, .. } = ctx;
        let sut = ctx.sut(valid);
        assert_eq!(sut.outputs.len(), 4);
        assert!(sut.outputs.contains_key(&HumidAirParam::W));

        // When
        let _ = sut.enthalpy().unwrap();
        let _ = sut.wet_bulb_temperature().unwrap();
        let _ = sut.density().unwrap();
        let _ = sut.density_da().unwrap();

        // Then
        assert!(sut.outputs.contains_key(&HumidAirParam::Hha));
        assert!(sut.outputs.contains_key(&HumidAirParam::TWetBulb));
        assert!(sut.outputs.contains_key(&HumidAirParam::Vha));
        assert!(sut.outputs.contains_key(&HumidAirParam::Vda));
    }

    #[rstest]
    fn update_output_cache(ctx: Context) {
        // Given
        let Context { pressure, relative_humidity, valid, .. } = ctx;
        let mut sut = ctx.sut(valid);
        let initial_enthalpy = sut.enthalpy().unwrap();

        // When
        sut.update(pressure, HumidAirInput::temperature(303.15), relative_humidity).unwrap();

        // Then
        assert_eq!(sut.outputs.len(), 4);
        assert!(sut.outputs.contains_key(&HumidAirParam::W));
        assert!(!sut.outputs.contains_key(&HumidAirParam::Hha));
        assert!((sut.enthalpy().unwrap() - initial_enthalpy).abs() > 1e3);
    }

    #[rstest]
    fn thread_safety(ctx: Context) {
        // Given
        const THREADS: usize = 8;
        let Context { valid, .. } = ctx;
        let reference = ctx.sut(valid);
        let expected = [
            reference.abs_humidity().unwrap(),
            reference.enthalpy().unwrap(),
            reference.wet_bulb_temperature().unwrap(),
            reference.dew_temperature().unwrap(),
            reference.density().unwrap(),
            reference.density_da().unwrap(),
            reference.specific_heat().unwrap(),
        ];
        let sut = ctx.sut(valid);
        let barrier = Barrier::new(THREADS);

        // When
        let results: Vec<[f64; 7]> = thread::scope(|scope| {
            let handles = (0..THREADS)
                .map(|thread_id| {
                    let sut = &sut;
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        let getters: [fn(&HumidAir) -> OutputResult<f64>; 7] = [
                            HumidAir::abs_humidity,
                            HumidAir::enthalpy,
                            HumidAir::wet_bulb_temperature,
                            HumidAir::dew_temperature,
                            HumidAir::density,
                            HumidAir::density_da,
                            HumidAir::specific_heat,
                        ];
                        let mut values = [0.0; 7];
                        for pass in 0..2 {
                            for offset in 0..getters.len() {
                                let idx = (thread_id + pass + offset) % getters.len();
                                values[idx] = getters[idx](sut).unwrap();
                            }
                        }
                        values
                    })
                })
                .collect::<Vec<_>>();
            handles.into_iter().map(|h| h.join().expect("reader thread should not panic")).collect()
        });

        // Then
        for actual in results {
            for (actual, expected) in actual.into_iter().zip(expected) {
                assert_relative_eq!(actual, expected);
            }
        }
    }
}
