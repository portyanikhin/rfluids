/// `CoolProp` substance parameters.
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
/// assert_eq!(SubstanceParam::Aliases.as_ref(), "aliases");
/// assert_eq!(SubstanceParam::Aliases.to_string(), "aliases");
/// assert_eq!(SubstanceParam::from_str("aliases"), Ok(SubstanceParam::Aliases));
/// assert_eq!(SubstanceParam::try_from("ALIASES"), Ok(SubstanceParam::Aliases));
/// ```
///
/// # See Also
///
/// - [CoolProp High-Level API](https://coolprop.org/coolprop/HighLevelAPI.html)
/// - [Substance Information](https://coolprop.org/coolprop/HighLevelAPI.html#fluid-information)
/// - [`CoolProp::get_substance_param`](crate::native::CoolProp::get_substance_param)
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
    strum_macros::IntoStaticStr,
)]
#[strum(
    ascii_case_insensitive,
    parse_err_ty = crate::ParseError,
    parse_err_fn = crate::ParseError::new::<Self>
)]
#[non_exhaustive]
pub enum SubstanceParam {
    /// Name.
    #[strum(to_string = "name")]
    Name,

    /// `"true"` if is pure, `"false"` otherwise.
    #[strum(to_string = "pure", serialize = "is_pure", serialize = "IsPure")]
    IsPure,

    /// List of aliases _(delimited by
    /// [`ConfigKey::ListPunctuation`](crate::io::ConfigKey::ListPunctuation), `','` by default)_.
    #[strum(to_string = "aliases")]
    Aliases,

    /// List of aliases _(pipe-separated, independent of
    /// [`ConfigKey::ListPunctuation`](crate::io::ConfigKey::ListPunctuation))_.
    #[strum(to_string = "aliases_bar", serialize = "AliasesBar")]
    AliasesBar,

    /// Name used in `REFPROP`.
    #[strum(to_string = "REFPROP_name", serialize = "RefpropName")]
    RefpropName,

    /// Chemical Abstracts Service (CAS) registry number.
    #[strum(to_string = "CAS", serialize = "CAS_number")]
    Cas,

    /// International Chemical Identifier (InChI).
    #[strum(to_string = "InChI", serialize = "INCHI_STRING")]
    Inchi,

    /// Hashed version of the International Chemical Identifier (InChIKey).
    #[strum(to_string = "InChIKey", serialize = "INCHI_Key")]
    InchiKey,

    /// [`ChemSpider`](https://www.chemspider.com/) identifier.
    #[strum(to_string = "CHEMSPIDER_ID", serialize = "ChemSpiderId")]
    ChemSpiderId,

    /// Simplified Molecular Input Line Entry System (SMILES) string.
    #[strum(to_string = "SMILES")]
    Smiles,

    /// ASHRAE Standard 34 safety rating.
    #[strum(to_string = "ASHRAE34")]
    Ashrae34,

    /// URL to a `2D` molecular structure image.
    #[strum(to_string = "2DPNG_URL", serialize = "TwoDPngUrl")]
    TwoDPngUrl,

    /// Equation of state BibTeX key.
    #[strum(to_string = "BibTeX-EOS", serialize = "BibTeX_EOS", serialize = "BibtexEos")]
    BibtexEos,

    /// Ideal gas specific heat equation BibTeX key.
    #[strum(to_string = "BibTeX-CP0", serialize = "BibTeX_CP0", serialize = "BibtexCp0")]
    BibtexCp0,

    /// Thermal conductivity equation BibTeX key.
    #[strum(
        to_string = "BibTeX-CONDUCTIVITY",
        serialize = "BibTeX_CONDUCTIVITY",
        serialize = "BibtexConductivity"
    )]
    BibtexConductivity,

    /// Melting line equation BibTeX key.
    #[strum(
        to_string = "BibTeX-MELTING_LINE",
        serialize = "BibTeX_MELTING_LINE",
        serialize = "BibtexMeltingLine"
    )]
    BibtexMeltingLine,

    /// Surface tension equation BibTeX key.
    #[strum(
        to_string = "BibTeX-SURFACE_TENSION",
        serialize = "BibTeX_SURFACE_TENSION",
        serialize = "BibtexSurfaceTension"
    )]
    BibtexSurfaceTension,

    /// Viscosity equation BibTeX key.
    #[strum(
        to_string = "BibTeX-VISCOSITY",
        serialize = "BibTeX_VISCOSITY",
        serialize = "BibtexViscosity"
    )]
    BibtexViscosity,

    /// Chemical formula in LaTeX form _(if available)_.
    #[strum(to_string = "formula")]
    Formula,

    /// JSON representation of metadata as stored in `CoolProp`.
    #[strum(to_string = "JSON", serialize = "Metadata")]
    Metadata,
}

#[cfg(feature = "serde")]
crate::serde::impl_serde_str!(SubstanceParam);

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use rstest::*;

    use super::{SubstanceParam::*, *};

    #[rstest]
    #[case(Name, "name")]
    #[case(IsPure, "pure")]
    #[case(Aliases, "aliases")]
    #[case(AliasesBar, "aliases_bar")]
    #[case(RefpropName, "REFPROP_name")]
    #[case(Cas, "CAS")]
    #[case(Inchi, "InChI")]
    #[case(InchiKey, "InChIKey")]
    #[case(ChemSpiderId, "CHEMSPIDER_ID")]
    #[case(Smiles, "SMILES")]
    #[case(Ashrae34, "ASHRAE34")]
    #[case(TwoDPngUrl, "2DPNG_URL")]
    #[case(BibtexEos, "BibTeX-EOS")]
    #[case(BibtexCp0, "BibTeX-CP0")]
    #[case(BibtexConductivity, "BibTeX-CONDUCTIVITY")]
    #[case(BibtexMeltingLine, "BibTeX-MELTING_LINE")]
    #[case(BibtexSurfaceTension, "BibTeX-SURFACE_TENSION")]
    #[case(BibtexViscosity, "BibTeX-VISCOSITY")]
    #[case(Formula, "formula")]
    #[case(Metadata, "JSON")]
    fn as_str(#[case] sut: SubstanceParam, #[case] expected: &str) {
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
    #[case(vec!["name", "Name"], Name)]
    #[case(vec!["pure", "is_pure", "IsPure"], IsPure)]
    #[case(vec!["aliases", "Aliases"], Aliases)]
    #[case(vec!["aliases_bar", "AliasesBar"], AliasesBar)]
    #[case(vec!["REFPROP_name", "RefpropName"], RefpropName)]
    #[case(vec!["CAS", "CAS_number", "Cas"], Cas)]
    #[case(vec!["InChI", "INCHI_STRING", "Inchi"], Inchi)]
    #[case(vec!["InChIKey", "INCHI_Key", "InchiKey"], InchiKey)]
    #[case(vec!["CHEMSPIDER_ID", "ChemSpiderId"], ChemSpiderId)]
    #[case(vec!["SMILES", "smiles"], Smiles)]
    #[case(vec!["2DPNG_URL", "TwoDPngUrl"], TwoDPngUrl)]
    #[case(vec!["BibTeX-EOS", "BibTeX_EOS", "BibtexEos"], BibtexEos)]
    #[case(vec!["BibTeX-CP0", "BibTeX_CP0", "BibtexCp0"], BibtexCp0)]
    #[case(
        vec!["BibTeX-CONDUCTIVITY", "BibTeX_CONDUCTIVITY", "BibtexConductivity"],
        BibtexConductivity
    )]
    #[case(
        vec!["BibTeX-MELTING_LINE", "BibTeX_MELTING_LINE", "BibtexMeltingLine"],
        BibtexMeltingLine
    )]
    #[case(
        vec!["BibTeX-SURFACE_TENSION", "BibTeX_SURFACE_TENSION", "BibtexSurfaceTension"],
        BibtexSurfaceTension
    )]
    #[case(vec!["BibTeX-VISCOSITY", "BibTeX_VISCOSITY", "BibtexViscosity"], BibtexViscosity)]
    #[case(vec!["formula", "Formula"], Formula)]
    #[case(vec!["JSON", "Metadata"], Metadata)]
    fn from_valid_str<'a>(#[case] valid: Vec<&'a str>, #[case] expected: SubstanceParam) {
        for s in valid {
            // When
            let res1 = SubstanceParam::from_str(s).unwrap();
            let res2 = SubstanceParam::try_from(s).unwrap();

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
        let res1 = SubstanceParam::from_str(invalid);
        let res2 = SubstanceParam::try_from(invalid);

        // Then
        assert!(res1.is_err());
        assert!(res2.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(Name, r#""name""#)]
    #[case(AliasesBar, r#""aliases_bar""#)]
    #[case(Cas, r#""CAS""#)]
    #[case(Metadata, r#""JSON""#)]
    fn serde(#[case] sut: SubstanceParam, #[case] expected: &str) {
        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: SubstanceParam = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""AliasesBar""#, AliasesBar)]
    #[case(r#""CAS_number""#, Cas)]
    #[case(r#""Metadata""#, Metadata)]
    fn serde_aliases(#[case] json: &str, #[case] expected: SubstanceParam) {
        // When
        let res: SubstanceParam = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""""#)]
    #[case(r#""unknown""#)]
    fn serde_invalid_str(#[case] json: &str) {
        // When
        let res: Result<SubstanceParam, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_type() {
        // When
        let res: Result<SubstanceParam, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }
}
