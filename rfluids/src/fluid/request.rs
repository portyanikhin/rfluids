use super::FluidStateError;
use crate::io::{FluidInput, FluidInputPair, FluidInputPairError, FluidParam, Phase};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FluidUpdateRequest {
    pub(crate) input_pair: FluidInputPair,
    pub(crate) value1: f64,
    pub(crate) value2: f64,
    pub(crate) phase: Phase,
}

impl FluidUpdateRequest {
    pub(crate) fn try_new(
        input1: FluidInput,
        input2: FluidInput,
        phase: Phase,
    ) -> Result<Self, FluidStateError> {
        let input_pair = FluidInputPair::try_from((input1.key(), input2.key()))
            .map_err(|FluidInputPairError(p1, p2)| FluidStateError::InvalidInputPair(p1, p2))?;
        if !input1.value().is_finite() || !input2.value().is_finite() {
            return Err(FluidStateError::InvalidInputValue);
        }
        let (value1, value2) =
            if <(FluidParam, FluidParam)>::from(input_pair) == (input1.key(), input2.key()) {
                (input1.value(), input2.value())
            } else {
                (input2.value(), input1.value())
            };
        Ok(Self { input_pair, value1, value2, phase })
    }
}

impl From<FluidUpdateRequest> for (FluidInput, FluidInput) {
    fn from(request: FluidUpdateRequest) -> Self {
        let keys: (FluidParam, FluidParam) = request.input_pair.into();
        (FluidInput::new(keys.0, request.value1), FluidInput::new(keys.1, request.value2))
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;
    use crate::test::assert_relative_eq;

    #[test]
    fn into_inputs() {
        // Given
        let sut = FluidUpdateRequest {
            input_pair: FluidInputPair::PT,
            value1: 101_325.0,
            value2: 293.15,
            phase: Phase::NotImposed,
        };

        // When
        let res: (FluidInput, FluidInput) = sut.into();

        // Then
        assert_eq!(res.0.key(), FluidParam::P);
        assert_eq!(res.0.value(), sut.value1);
        assert_eq!(res.1.key(), FluidParam::T);
        assert_eq!(res.1.value(), sut.value2);
    }

    #[test]
    fn try_new_valid_inputs_with_invariant_order() {
        // Given
        let input1 = FluidInput::temperature(293.15);
        let input2 = FluidInput::pressure(101_325.0);

        // When
        let res1 = FluidUpdateRequest::try_new(input1, input2, Phase::Liquid).unwrap();
        let res2 = FluidUpdateRequest::try_new(input2, input1, Phase::Liquid).unwrap();
        let res3 = FluidUpdateRequest::try_new(input1, input2, Phase::Gas).unwrap();

        // Then
        assert_eq!(res1, res2);
        assert_ne!(res1, res3);
        assert_eq!(res1.input_pair, FluidInputPair::PT);
        assert_relative_eq!(res1.value1, 101_325.0);
        assert_relative_eq!(res1.value2, 293.15);
        assert_eq!(res1.phase, Phase::Liquid);
    }

    #[test]
    fn try_new_same_inputs() {
        // Given
        let input = FluidInput::pressure(101_325.0);

        // When
        let res = FluidUpdateRequest::try_new(input, input, Phase::NotImposed);

        // Then
        assert_eq!(res, Err(FluidStateError::InvalidInputPair(input.key(), input.key())));
    }

    #[rstest]
    fn try_new_non_finite_inputs(
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] temperature: f64,
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 101_325.0)] pressure: f64,
    ) {
        // Given
        let input1 = FluidInput::temperature(temperature);
        let input2 = FluidInput::pressure(pressure);

        // When
        let res = FluidUpdateRequest::try_new(input1, input2, Phase::NotImposed);

        // Then
        assert_eq!(res, Err(FluidStateError::InvalidInputValue));
    }
}
