use super::try_from;
use crate::ParseError;

/// Phase states of fluids and mixtures.
///
/// # Examples
///
/// Conversion between [`&str`](str):
///
/// ```
/// use std::str::FromStr;
///
/// use rfluids::prelude::*;
///
/// assert_eq!(Phase::Liquid.as_ref(), "phase_liquid");
/// assert_eq!(Phase::Liquid.to_string(), "phase_liquid");
/// assert_eq!(Phase::from_str("phase_liquid"), Ok(Phase::Liquid));
/// assert_eq!(Phase::try_from("liquid"), Ok(Phase::Liquid));
/// ```
///
/// Conversion between [`u8`]:
///
/// ```
/// use rfluids::prelude::*;
///
/// assert_eq!(u8::from(Phase::Gas), 5);
/// assert_eq!(Phase::try_from(5), Ok(Phase::Gas));
/// ```
///
/// Conversion between [`f64`]:
///
/// ```
/// use rfluids::prelude::*;
///
/// assert_eq!(Phase::try_from(5.0), Ok(Phase::Gas));
/// ```
///
/// # See Also
///
/// - [Imposing the Phase (Optional)](https://coolprop.org/coolprop/HighLevelAPI.html#imposing-the-phase-optional)
#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    PartialEq,
    strum_macros::AsRefStr,
    strum_macros::Display,
    strum_macros::EnumString,
    strum_macros::FromRepr,
    strum_macros::IntoStaticStr,
)]
#[strum(
    ascii_case_insensitive,
    parse_err_ty = crate::ParseError,
    parse_err_fn = crate::ParseError::new::<Self>
)]
#[repr(u8)]
pub enum Phase {
    /// Liquid _([`P`](crate::io::FluidParam::P) <
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) <
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical);
    /// above saturation)_.
    #[strum(to_string = "phase_liquid", serialize = "liquid")]
    Liquid = 0,

    /// Supercritical fluid _([`P`](crate::io::FluidParam::P) >
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) >
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical))_.
    #[strum(to_string = "phase_supercritical", serialize = "supercritical")]
    Supercritical = 1,

    /// Supercritical gas _([`P`](crate::io::FluidParam::P) <
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) >
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical))_.
    #[strum(
        to_string = "phase_supercritical_gas",
        serialize = "supercritical_gas",
        serialize = "SupercriticalGas"
    )]
    SupercriticalGas = 2,

    /// Supercritical liquid _([`P`](crate::io::FluidParam::P) >
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) <
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical))_.
    #[strum(
        to_string = "phase_supercritical_liquid",
        serialize = "supercritical_liquid",
        serialize = "SupercriticalLiquid"
    )]
    SupercriticalLiquid = 3,

    /// Critical point _([`P`](crate::io::FluidParam::P) =
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) =
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical))_.
    #[strum(
        to_string = "phase_critical_point",
        serialize = "critical_point",
        serialize = "CriticalPoint"
    )]
    CriticalPoint = 4,

    /// Gas _([`P`](crate::io::FluidParam::P) <
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) <
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical);
    /// below saturation)_.
    #[strum(to_string = "phase_gas", serialize = "gas")]
    Gas = 5,

    /// Two-phase fluid _([`P`](crate::io::FluidParam::P) <
    /// [`PCritical`](crate::io::FluidTrivialParam::PCritical) &
    /// [`T`](crate::io::FluidParam::T) <
    /// [`TCritical`](crate::io::FluidTrivialParam::TCritical);
    /// mixed liquid/gas)_.
    #[strum(
        to_string = "phase_twophase",
        serialize = "phase_two_phase",
        serialize = "two_phase",
        serialize = "TwoPhase"
    )]
    TwoPhase = 6,

    /// Unknown phase.
    #[strum(to_string = "phase_unknown", serialize = "unknown")]
    Unknown = 7,

    /// `CoolProp` to determine phase.
    #[strum(to_string = "phase_not_imposed", serialize = "not_imposed", serialize = "NotImposed")]
    NotImposed = 8,
}

impl From<Phase> for u8 {
    fn from(value: Phase) -> Self {
        value as u8
    }
}

impl TryFrom<u8> for Phase {
    type Error = ParseError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Phase::from_repr(value).ok_or_else(|| ParseError::new::<Self>(value))
    }
}

impl TryFrom<f64> for Phase {
    type Error = ParseError;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        try_from(value)
    }
}

#[cfg(feature = "serde")]
crate::serde::impl_serde_str!(Phase);

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use rstest::*;

    use super::{Phase::*, *};

    #[rstest]
    #[case(Liquid, "phase_liquid")]
    #[case(Supercritical, "phase_supercritical")]
    #[case(SupercriticalGas, "phase_supercritical_gas")]
    #[case(SupercriticalLiquid, "phase_supercritical_liquid")]
    #[case(CriticalPoint, "phase_critical_point")]
    #[case(Gas, "phase_gas")]
    #[case(TwoPhase, "phase_twophase")]
    #[case(Unknown, "phase_unknown")]
    #[case(NotImposed, "phase_not_imposed")]
    fn as_str(#[case] sut: Phase, #[case] expected: &str) {
        // When
        let str = sut.as_ref();
        let static_str: &'static str = sut.into();
        let display = sut.to_string();

        // Then
        assert_eq!(str, expected);
        assert_eq!(static_str, expected);
        assert_eq!(display, expected);
    }

    #[rstest]
    #[case(vec!["phase_liquid", "liquid"], Liquid)]
    #[case(vec!["phase_supercritical", "supercritical"], Supercritical)]
    #[case(vec!["phase_supercritical_gas", "supercritical_gas", "SupercriticalGas"], SupercriticalGas)]
    #[case(vec!["phase_supercritical_liquid", "supercritical_liquid", "SupercriticalLiquid"], SupercriticalLiquid)]
    #[case(vec!["phase_critical_point", "critical_point", "CriticalPoint"], CriticalPoint)]
    #[case(vec!["phase_gas", "gas"], Gas)]
    #[case(vec!["phase_twophase", "phase_two_phase", "two_phase", "TwoPhase"], TwoPhase)]
    #[case(vec!["phase_unknown", "unknown"], Unknown)]
    #[case(vec!["phase_not_imposed", "not_imposed", "NotImposed"], NotImposed)]
    fn from_valid_str(#[case] valid: Vec<&str>, #[case] expected: Phase) {
        for s in valid {
            // When
            let res1 = Phase::from_str(s).unwrap();
            let res2 = Phase::try_from(s).unwrap();

            // Then
            assert_eq!(res1, expected);
            assert_eq!(res2, expected);
        }
    }

    #[rstest]
    #[case("")]
    #[case("Hello, World!")]
    fn from_invalid_str(#[case] invalid: &str) {
        // When
        let err1 = Phase::from_str(invalid).unwrap_err();
        let err2 = Phase::try_from(invalid).unwrap_err();

        // Then
        assert_eq!(err1, err2);
        assert_eq!(err1.target(), "Phase");
        assert_eq!(err1.value(), invalid);
    }

    #[rstest]
    #[case(Liquid, 0)]
    #[case(Supercritical, 1)]
    #[case(SupercriticalGas, 2)]
    #[case(SupercriticalLiquid, 3)]
    #[case(CriticalPoint, 4)]
    #[case(Gas, 5)]
    #[case(TwoPhase, 6)]
    #[case(Unknown, 7)]
    #[case(NotImposed, 8)]
    fn into_u8(#[case] sut: Phase, #[case] expected: u8) {
        // When
        let res: u8 = sut.into();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(0, Liquid)]
    #[case(1, Supercritical)]
    #[case(2, SupercriticalGas)]
    #[case(3, SupercriticalLiquid)]
    #[case(4, CriticalPoint)]
    #[case(5, Gas)]
    #[case(6, TwoPhase)]
    #[case(7, Unknown)]
    #[case(8, NotImposed)]
    fn try_from_valid_u8_or_f64(#[case] valid: u8, #[case] expected: Phase) {
        // When
        let res1 = Phase::try_from(valid).unwrap();
        let res2 = Phase::try_from(f64::from(valid)).unwrap();

        // Then
        assert_eq!(res1, expected);
        assert_eq!(res2, expected);
    }

    #[rstest]
    #[case(9)]
    #[case(254)]
    #[case(255)]
    fn try_from_invalid_u8(#[case] invalid: u8) {
        // When
        let err = Phase::try_from(invalid).unwrap_err();

        // Then
        assert_eq!(err.target(), "Phase");
        assert_eq!(err.value(), invalid.to_string());
    }

    #[rstest]
    #[case(-1.0)]
    #[case(-0.9)]
    #[case(0.5)]
    #[case(5.9)]
    #[case(9.5)]
    #[case(255.0)]
    #[case(255.5)]
    #[case(100e3)]
    #[case(f64::NAN)]
    #[case(f64::INFINITY)]
    #[case(f64::NEG_INFINITY)]
    fn try_from_invalid_f64(#[case] invalid: f64) {
        // When
        let err = Phase::try_from(invalid).unwrap_err();

        // Then
        assert_eq!(err.target(), "Phase");
        assert_eq!(err.value(), invalid.to_string());
    }

    #[test]
    fn hash() {
        use std::{collections::HashSet, hash::Hash};

        use static_assertions::assert_impl_all;

        assert_impl_all!(Phase: Hash);

        // Given
        let sut = [Liquid, Liquid, Gas];

        // When
        let res = HashSet::from(sut);

        // Then
        assert_eq!(res.len(), 2);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(Liquid, r#""phase_liquid""#)]
    #[case(Supercritical, r#""phase_supercritical""#)]
    #[case(SupercriticalGas, r#""phase_supercritical_gas""#)]
    #[case(SupercriticalLiquid, r#""phase_supercritical_liquid""#)]
    #[case(CriticalPoint, r#""phase_critical_point""#)]
    #[case(Gas, r#""phase_gas""#)]
    #[case(TwoPhase, r#""phase_twophase""#)]
    #[case(Unknown, r#""phase_unknown""#)]
    #[case(NotImposed, r#""phase_not_imposed""#)]
    fn serde(#[case] sut: Phase, #[case] expected: &str) {
        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: Phase = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""liquid""#, Liquid)]
    #[case(r#""GAS""#, Gas)]
    #[case(r#""two_phase""#, TwoPhase)]
    #[case(r#""NotImposed""#, NotImposed)]
    fn serde_aliases(#[case] json: &str, #[case] expected: Phase) {
        // When
        let res: Phase = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""""#)]
    #[case(r#""plasma""#)]
    fn serde_invalid_str(#[case] json: &str) {
        // When
        let res: Result<Phase, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_type() {
        // When
        let res: Result<Phase, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }
}
