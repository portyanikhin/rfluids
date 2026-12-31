use std::fmt::{Display, Formatter};

use super::Substance;
use crate::fluid::backend::Backend;

/// Substance with specified `CoolProp` backend.
///
/// # [`serde`](https://crates.io/crates/serde) Support
///
/// Enable the `serde` feature to serialize and deserialize `SubstanceWithBackend`.
///
/// Serializes as a struct with `substance` and `backend` fields (sequence/binary formats are
/// also supported):
///
/// ```json
/// {"substance": {"pure": "Water"}, "backend": "IF97"}
/// ```
///
/// # See Also
///
/// - [`Substance`]
/// - [`Backend`]
/// - [`DefaultBackend`](crate::fluid::backend::DefaultBackend)
/// - [`Substance::with_backend`]
/// - [`Substance::with_default_backend`]
/// - [`Substance::into_with_backend`]
/// - [`Substance::into_with_default_backend`]
#[derive(Clone, Debug, PartialEq)]
pub struct SubstanceWithBackend {
    /// Substance.
    pub substance: Substance,
    /// `CoolProp` backend.
    pub backend: Backend,
}

impl SubstanceWithBackend {
    /// Returns name in the format `"<backend>::<substance>"`.
    ///
    /// This name is compatible with the `CoolProp` high-level API
    /// ([`CoolProp`](crate::native::CoolProp)), so it can be used directly there.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water = Substance::from(Pure::Water).into_with_default_backend();
    /// assert_eq!(water.name(), "HEOS::Water");
    ///
    /// let if97_water = Substance::from(Pure::Water).into_with_backend(BaseBackend::If97);
    /// assert_eq!(if97_water.name(), "IF97::Water");
    ///
    /// let incomp_water = Substance::from(IncompPure::Water).into_with_default_backend();
    /// assert_eq!(incomp_water.name(), "INCOMP::Water");
    /// ```
    ///
    /// # See Also
    ///
    /// - [`CoolProp::props_si`](crate::native::CoolProp::props_si)
    /// - [`CoolProp::props1_si`](crate::native::CoolProp::props1_si)
    /// - [`CoolProp::phase_si`](crate::native::CoolProp::phase_si)
    /// - [`Substance::name`]
    /// - [`Backend::name`]
    #[must_use]
    pub fn name(&self) -> String {
        self.to_string()
    }
}

impl Display for SubstanceWithBackend {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}::{}", self.backend, self.substance)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for SubstanceWithBackend {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut state = serializer.serialize_struct("SubstanceWithBackend", 2)?;
        state.serialize_field("substance", &self.substance)?;
        state.serialize_field("backend", &self.backend)?;
        state.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for SubstanceWithBackend {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor};

        struct SubstanceWithBackendVisitor;

        impl<'de> Visitor<'de> for SubstanceWithBackendVisitor {
            type Value = SubstanceWithBackend;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct SubstanceWithBackend")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let substance: Substance =
                    seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let backend: Backend =
                    seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                Ok(SubstanceWithBackend { substance, backend })
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut substance: Option<Substance> = None;
                let mut backend: Option<Backend> = None;
                while let Some(key) = map.next_key::<crate::serde::FieldKey<'de>>()? {
                    match key.as_str() {
                        "substance" => {
                            if substance.is_some() {
                                return Err(de::Error::duplicate_field("substance"));
                            }
                            substance = Some(map.next_value()?);
                        }
                        "backend" => {
                            if backend.is_some() {
                                return Err(de::Error::duplicate_field("backend"));
                            }
                            backend = Some(map.next_value()?);
                        }
                        _ => {
                            let _ = map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let substance = substance.ok_or_else(|| de::Error::missing_field("substance"))?;
                let backend = backend.ok_or_else(|| de::Error::missing_field("backend"))?;
                Ok(SubstanceWithBackend { substance, backend })
            }
        }

        deserializer.deserialize_struct(
            "SubstanceWithBackend",
            &["substance", "backend"],
            SubstanceWithBackendVisitor,
        )
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;
    use crate::{fluid::backend::*, substance::*};

    #[rstest]
    #[case(Substance::from(Pure::R32).into_with_default_backend(), "HEOS::R32")]
    #[case(Substance::from(Pure::Water).into_with_backend(BaseBackend::If97), "IF97::Water")]
    #[case(
        Substance::from(Pure::Water).into_with_backend(BaseBackend::Srk.with(TabularMethod::Ttse)),
        "TTSE&SRK::Water"
    )]
    #[case(Substance::from(IncompPure::Water).into_with_default_backend(), "INCOMP::Water")]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend(), "HEOS::R444A.mix")]
    #[case(
        Substance::from(BinaryMixKind::MPG.with_fraction(0.4).unwrap()).into_with_default_backend(),
        "INCOMP::MPG[0.4]"
    )]
    #[case(
        Substance::from(CustomMix::mole_based(
            [(Pure::Methanol, 0.1), (Pure::Ethanol, 0.1), (Pure::Water, 0.8)]
        ).unwrap()).into_with_default_backend(),
        "HEOS::Water[0.8]&Ethanol[0.1]&Methanol[0.1]"
    )]
    fn name(#[case] sut: SubstanceWithBackend, #[case] expected: &str) {
        // When
        let res = sut.name();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(Substance::from(Pure::R32).into_with_default_backend(), "HEOS::R32")]
    #[case(Substance::from(Pure::Water).into_with_backend(BaseBackend::If97), "IF97::Water")]
    #[case(
        Substance::from(Pure::Water).into_with_backend(BaseBackend::Srk.with(TabularMethod::Ttse)),
        "TTSE&SRK::Water"
    )]
    #[case(Substance::from(IncompPure::Water).into_with_default_backend(), "INCOMP::Water")]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend(), "HEOS::R444A.mix")]
    #[case(
        Substance::from(BinaryMixKind::MPG.with_fraction(0.4).unwrap()).into_with_default_backend(),
        "INCOMP::MPG[0.4]"
    )]
    #[case(
        Substance::from(CustomMix::mole_based(
            [(Pure::Methanol, 0.1), (Pure::Ethanol, 0.1), (Pure::Water, 0.8)]
        ).unwrap()).into_with_default_backend(),
        "HEOS::Water[0.8]&Ethanol[0.1]&Methanol[0.1]"
    )]
    fn display(#[case] sut: SubstanceWithBackend, #[case] expected: &str) {
        // When
        let res = sut.to_string();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        Substance::from(Pure::Water).into_with_backend(BaseBackend::If97),
        r#"{"substance":{"pure":"Water"},"backend":"IF97"}"#
    )]
    #[case(
        Substance::from(BinaryMixKind::MPG.with_fraction(0.4).unwrap())
            .into_with_backend(BaseBackend::Heos.with(TabularMethod::Ttse)),
        r#"{"substance":{"binary_mix":{"kind":"MPG","fraction":0.4}},"backend":"TTSE&HEOS"}"#
    )]
    fn serde(#[case] sut: SubstanceWithBackend, #[case] expected: &str) {
        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: SubstanceWithBackend = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_unknown_field() {
        // When
        let res: SubstanceWithBackend =
            serde_json::from_str(r#"{"substance":{"pure":"H2O"},"backend":"if97","extra":true}"#)
                .unwrap();

        // Then
        assert_eq!(res, Substance::from(Pure::Water).into_with_backend(BaseBackend::If97));
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"backend":"IF97"}"#)]
    #[case(r#"{"substance":{"pure":"Water"}}"#)]
    fn serde_missing_field(#[case] json: &str) {
        // When
        let res: Result<SubstanceWithBackend, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"substance":{"pure":"Water"},"substance":{"pure":"R32"},"backend":"HEOS"}"#)]
    #[case(r#"{"substance":{"pure":"Water"},"backend":"HEOS","backend":"IF97"}"#)]
    fn serde_duplicate_field(#[case] json: &str) {
        // When
        let res: Result<SubstanceWithBackend, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"substance":"bad","backend":"HEOS"}"#)]
    #[case(r#"{"substance":{"pure":"Water"},"backend":"Unknown"}"#)]
    fn serde_invalid_value(#[case] json: &str) {
        // When
        let res: Result<SubstanceWithBackend, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("{1:2}")]
    #[case(r#"{"extra":invalid}"#)]
    fn serde_malformed(#[case] json: &str) {
        // When
        let res: Result<SubstanceWithBackend, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_type() {
        // When
        let res: Result<SubstanceWithBackend, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_writer_error() {
        // Given
        let sut = Substance::from(Pure::Water).into_with_backend(BaseBackend::If97);
        let json = serde_json::to_string(&sut).unwrap();

        // When / Then
        for len in 0..json.len() {
            let mut buf = vec![0u8; len];
            assert!(serde_json::to_writer(buf.as_mut_slice(), &sut).is_err());
        }
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(Substance::from(Pure::Water).into_with_backend(BaseBackend::If97))]
    #[case(
        Substance::from(BinaryMixKind::MPG.with_fraction(0.4).unwrap())
            .into_with_backend(BaseBackend::Heos.with(TabularMethod::Ttse))
    )]
    #[case(
        Substance::from(CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]).unwrap())
            .into_with_default_backend()
    )]
    fn serde_binary(#[case] sut: SubstanceWithBackend) {
        // When
        let bytes = postcard::to_allocvec(&sut).unwrap();
        let deserialized: SubstanceWithBackend = postcard::from_bytes(&bytes).unwrap();

        // Then
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_seq() {
        // When
        let res: SubstanceWithBackend =
            serde_json::from_str(r#"[{"pure":"Water"},"IF97"]"#).unwrap();

        // Then
        assert_eq!(res, Substance::from(Pure::Water).into_with_backend(BaseBackend::If97));
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("[]")]
    #[case(r#"[{"pure":"Water"}]"#)]
    #[case(r#"["bad","HEOS"]"#)]
    #[case(r#"[{"pure":"Water"},"Unknown"]"#)]
    fn serde_seq_invalid(#[case] json: &str) {
        // When
        let res: Result<SubstanceWithBackend, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }
}
