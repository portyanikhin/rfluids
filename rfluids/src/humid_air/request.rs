use super::HumidAirStateError;
use crate::{
    io::{HumidAirInput, HumidAirParam},
    native::CoolProp,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HumidAirUpdateRequest(
    pub(crate) HumidAirInput,
    pub(crate) HumidAirInput,
    pub(crate) HumidAirInput,
);

impl HumidAirUpdateRequest {
    pub(crate) fn probe(&self) -> crate::native::Result<(HumidAirParam, f64)> {
        let keys = [self.0.key(), self.1.key(), self.2.key()];
        let key = [HumidAirParam::W, HumidAirParam::T, HumidAirParam::P]
            .into_iter()
            .find(|candidate| !keys.contains(candidate))
            .unwrap_or(HumidAirParam::PsiW);
        CoolProp::ha_props_si(
            key,
            self.0.key(),
            self.0.value(),
            self.1.key(),
            self.1.value(),
            self.2.key(),
            self.2.value(),
        )
        .map(|value| (key, value))
    }
}

impl TryFrom<(HumidAirInput, HumidAirInput, HumidAirInput)> for HumidAirUpdateRequest {
    type Error = HumidAirStateError;

    fn try_from(
        inputs: (HumidAirInput, HumidAirInput, HumidAirInput),
    ) -> Result<Self, Self::Error> {
        let mut inputs: [HumidAirInput; 3] = inputs.into();
        if inputs[0].key() == inputs[1].key()
            || inputs[0].key() == inputs[2].key()
            || inputs[1].key() == inputs[2].key()
        {
            return Err(HumidAirStateError::InvalidInputs(
                inputs[0].key(),
                inputs[1].key(),
                inputs[2].key(),
            ));
        }
        if !inputs.iter().all(|x| x.value().is_finite()) {
            return Err(HumidAirStateError::InvalidInputValue);
        }
        inputs.sort_unstable_by_key(|x| <&'static str>::from(x.key()));
        Ok(Self(inputs[0], inputs[1], inputs[2]))
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;
    use crate::test::assert_relative_eq;

    #[rstest]
    #[case(
        (
            HumidAirInput::pressure(101_325.0),
            HumidAirInput::temperature(293.15),
            HumidAirInput::rel_humidity(0.5),
        ),
        HumidAirParam::W,
        7.293_697_701_992_549e-3
    )]
    #[case(
        (
            HumidAirInput::pressure(101_325.0),
            HumidAirInput::abs_humidity(7.293_697_701_992_549e-3),
            HumidAirInput::rel_humidity(0.5),
        ),
        HumidAirParam::T,
        293.15
    )]
    #[case(
        (
            HumidAirInput::pressure(101_325.0),
            HumidAirInput::temperature(293.15),
            HumidAirInput::abs_humidity(7.293_697_701_992_549e-3),
        ),
        HumidAirParam::PsiW,
        1.159_130_506_217_982_9e-2
    )]
    fn probe(
        #[case] inputs: (HumidAirInput, HumidAirInput, HumidAirInput),
        #[case] expected_key: HumidAirParam,
        #[case] expected_value: f64,
    ) {
        // Given
        let sut = HumidAirUpdateRequest::try_from(inputs).unwrap();

        // When
        let (key, value) = sut.probe().unwrap();

        // Then
        assert_eq!(key, expected_key);
        assert_relative_eq!(value, expected_value);
    }

    #[rstest]
    #[case((
        HumidAirInput::temperature(293.15),
        HumidAirInput::abs_humidity(7.293_697_701_992_549e-3),
        HumidAirInput::rel_humidity(0.5),
    ))]
    #[case((
        HumidAirInput::pressure(-1.0),
        HumidAirInput::temperature(-1.0),
        HumidAirInput::rel_humidity(1.5),
    ))]
    #[case((
        HumidAirInput::enthalpy(1e9),
        HumidAirInput::pressure(101_325.0),
        HumidAirInput::rel_humidity(2.0),
    ))]
    fn probe_invalid_state(#[case] inputs: (HumidAirInput, HumidAirInput, HumidAirInput)) {
        // Given
        let sut = HumidAirUpdateRequest::try_from(inputs).unwrap();

        // When
        let res = sut.probe();

        // Then
        assert!(res.is_err());
    }

    #[test]
    fn try_from_valid_inputs_with_invariant_order() {
        // Given
        let pressure = HumidAirInput::pressure(101_325.0);
        let temperature = HumidAirInput::temperature(293.15);
        let rel_humidity = HumidAirInput::rel_humidity(0.5);
        let permutations = [
            (pressure, temperature, rel_humidity),
            (pressure, rel_humidity, temperature),
            (temperature, pressure, rel_humidity),
            (temperature, rel_humidity, pressure),
            (rel_humidity, pressure, temperature),
            (rel_humidity, temperature, pressure),
        ];

        // When
        let results: Vec<_> = permutations
            .into_iter()
            .map(|inputs| HumidAirUpdateRequest::try_from(inputs).unwrap())
            .collect();

        // Then
        for res in &results {
            assert_eq!(*res, results[0]);
            assert_eq!(res.0, pressure);
            assert_eq!(res.1, rel_humidity);
            assert_eq!(res.2, temperature);
        }
    }

    #[rstest]
    #[case(
        (
            HumidAirInput::pressure(101_325.0),
            HumidAirInput::altitude(300.0).unwrap(),
            HumidAirInput::rel_humidity(0.5),
        ),
        (HumidAirParam::P, HumidAirParam::P, HumidAirParam::R)
    )]
    #[case(
        (
            HumidAirInput::pressure(101_325.0),
            HumidAirInput::rel_humidity(0.5),
            HumidAirInput::altitude(300.0).unwrap(),
        ),
        (HumidAirParam::P, HumidAirParam::R, HumidAirParam::P)
    )]
    #[case(
        (
            HumidAirInput::rel_humidity(0.5),
            HumidAirInput::pressure(101_325.0),
            HumidAirInput::altitude(300.0).unwrap(),
        ),
        (HumidAirParam::R, HumidAirParam::P, HumidAirParam::P)
    )]
    fn try_from_non_unique_inputs(
        #[case] inputs: (HumidAirInput, HumidAirInput, HumidAirInput),
        #[case] expected: (HumidAirParam, HumidAirParam, HumidAirParam),
    ) {
        // When
        let res = HumidAirUpdateRequest::try_from(inputs);

        // Then
        assert_eq!(res, Err(HumidAirStateError::InvalidInputs(expected.0, expected.1, expected.2)));
    }

    #[rstest]
    #[case(f64::INFINITY, 293.15, 0.5)]
    #[case(101_325.0, f64::INFINITY, 0.5)]
    #[case(101_325.0, 293.15, f64::INFINITY)]
    #[case(f64::NEG_INFINITY, 293.15, 0.5)]
    #[case(101_325.0, f64::NEG_INFINITY, 0.5)]
    #[case(101_325.0, 293.15, f64::NEG_INFINITY)]
    #[case(f64::NAN, 293.15, 0.5)]
    #[case(101_325.0, f64::NAN, 0.5)]
    #[case(101_325.0, 293.15, f64::NAN)]
    fn try_from_non_finite_inputs(
        #[case] pressure: f64,
        #[case] temperature: f64,
        #[case] rel_humidity: f64,
    ) {
        // Given
        let input1 = HumidAirInput::pressure(pressure);
        let input2 = HumidAirInput::temperature(temperature);
        let input3 = HumidAirInput::rel_humidity(rel_humidity);

        // When
        let res = HumidAirUpdateRequest::try_from((input1, input2, input3));

        // Then
        assert_eq!(res, Err(HumidAirStateError::InvalidInputValue));
    }
}
