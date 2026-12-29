use std::path::{Path, PathBuf};

use rfluids::{
    native::CoolPropError,
    prelude::{ConfigKey::*, *},
};
use rstest::*;

#[rstest]
#[case(AssumeCriticalPointIsStable)]
#[case(CriticalWithin1Uk)]
#[case(DontCheckPropLimits)]
#[case(EnableCriticalSplines)]
#[case(EnableSuperancillaries)]
#[case(HenrysLawToGenerateVleGuesses)]
#[case(NormalizeGasConstants)]
#[case(OverwriteBinaryInteraction)]
#[case(OverwriteDepartureFn)]
#[case(OverwriteSubstances)]
#[case(UseGuessesInPropsSi)]
#[case(RefpropDontEstimateInteractionParams)]
#[case(RefpropIgnoreErrorEstimatedInteractionParams)]
#[case(RefpropUseGerg)]
#[case(RefpropUsePengRobinson)]
#[case(AllowSvdSbtlInPropsSi)]
#[case(SaveRawTables)]
#[case(VtPrAlwaysReloadLib)]
#[case("ASSUME_CRITICAL_POINT_STABLE")]
#[case("CRITICAL_WITHIN_1UK")]
#[case("DONT_CHECK_PROPERTY_LIMITS")]
#[case("CRITICAL_SPLINES_ENABLED")]
#[case("ENABLE_SUPERANCILLARIES")]
#[case("HENRYS_LAW_TO_GENERATE_VLE_GUESSES")]
#[case("NORMALIZE_GAS_CONSTANTS")]
#[case("OVERWRITE_BINARY_INTERACTION")]
#[case("OVERWRITE_DEPARTURE_FUNCTION")]
#[case("OVERWRITE_FLUIDS")]
#[case("USE_GUESSES_IN_PROPSSI")]
#[case("REFPROP_DONT_ESTIMATE_INTERACTION_PARAMETERS")]
#[case("REFPROP_IGNORE_ERROR_ESTIMATED_INTERACTION_PARAMETERS")]
#[case("REFPROP_USE_GERG")]
#[case("REFPROP_USE_PENGROBINSON")]
#[case("ALLOW_SVDSBTL_IN_PROPSSI")]
#[case("SAVE_RAW_TABLES")]
#[case("VTPR_ALWAYS_RELOAD_LIBRARY")]
fn set_config_bool(#[case] key: impl AsRef<str> + Clone) {
    // Given
    let value = true;

    // When
    let res1 = CoolProp::set_config(key.clone(), value);
    let res2 = CoolProp::set_config(key, !value);

    // Then
    assert!(res1.is_ok());
    assert!(res2.is_ok());
}

#[rstest]
#[case(PhaseEnvelopeStartPressurePa)]
#[case(RUCodata)]
#[case(SpinodalMinDelta)]
#[case(MaxTableDirSizeInGb)]
#[case("PHASE_ENVELOPE_STARTING_PRESSURE_PA")]
#[case("R_U_CODATA")]
#[case("SPINODAL_MINIMUM_DELTA")]
#[case("MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB")]
fn set_config_float(#[case] key: impl AsRef<str>) {
    // Given
    let value = 42.0;

    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert!(res.is_ok());
}

#[rstest]
#[case(FloatPunctuation)]
#[case(ListPunctuation)]
#[case("FLOAT_PUNCTUATION")]
#[case("LIST_STRING_DELIMITER")]
fn set_config_char(#[case] key: impl AsRef<str>, #[values('.', ',', ';')] value: char) {
    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert!(res.is_ok());
}

#[rstest]
#[case(AltRefpropPath)]
#[case(AltRefpropLibPath)]
#[case(AltRefpropHmxBncPath)]
#[case(AltSvdTablesPath)]
#[case(AltTablesPath)]
#[case(VtPrUnifacPath)]
#[case("ALTERNATIVE_REFPROP_PATH")]
#[case("ALTERNATIVE_REFPROP_LIBRARY_PATH")]
#[case("ALTERNATIVE_REFPROP_HMX_BNC_PATH")]
#[case("ALTERNATIVE_SVDTABLES_DIRECTORY")]
#[case("ALTERNATIVE_TABLES_DIRECTORY")]
#[case("VTPR_UNIFAC_PATH")]
fn set_config_path(#[case] key: impl AsRef<str>) {
    // Given
    let value = Path::new("foo/bar");

    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert!(res.is_ok());
}

#[rstest]
#[case(AltRefpropPath)]
#[case(AltRefpropLibPath)]
#[case(AltRefpropHmxBncPath)]
#[case(AltSvdTablesPath)]
#[case(AltTablesPath)]
#[case(VtPrUnifacPath)]
#[case("ALTERNATIVE_REFPROP_PATH")]
#[case("ALTERNATIVE_REFPROP_LIBRARY_PATH")]
#[case("ALTERNATIVE_REFPROP_HMX_BNC_PATH")]
#[case("ALTERNATIVE_SVDTABLES_DIRECTORY")]
#[case("ALTERNATIVE_TABLES_DIRECTORY")]
#[case("VTPR_UNIFAC_PATH")]
fn set_config_path_buf(#[case] key: impl AsRef<str>) {
    // Given
    let value = PathBuf::from("foo/bar");

    // When
    let res = CoolProp::set_config(key, &value);

    // Then
    assert!(res.is_ok());
}

#[rstest]
#[case(AltRefpropPath)]
#[case(AltRefpropLibPath)]
#[case(AltRefpropHmxBncPath)]
#[case(AltSvdTablesPath)]
#[case(AltTablesPath)]
#[case(VtPrUnifacPath)]
#[case("ALTERNATIVE_REFPROP_PATH")]
#[case("ALTERNATIVE_REFPROP_LIBRARY_PATH")]
#[case("ALTERNATIVE_REFPROP_HMX_BNC_PATH")]
#[case("ALTERNATIVE_SVDTABLES_DIRECTORY")]
#[case("ALTERNATIVE_TABLES_DIRECTORY")]
#[case("VTPR_UNIFAC_PATH")]
fn set_config_option_path(
    #[case] key: impl AsRef<str>,
    #[values(None, Some(Path::new("foo/bar")))] value: Option<&Path>,
) {
    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert!(res.is_ok());
}

#[rstest]
#[case(AltRefpropPath)]
#[case(AltRefpropLibPath)]
#[case(AltRefpropHmxBncPath)]
#[case(AltSvdTablesPath)]
#[case(AltTablesPath)]
#[case(VtPrUnifacPath)]
#[case("ALTERNATIVE_REFPROP_PATH")]
#[case("ALTERNATIVE_REFPROP_LIBRARY_PATH")]
#[case("ALTERNATIVE_REFPROP_HMX_BNC_PATH")]
#[case("ALTERNATIVE_SVDTABLES_DIRECTORY")]
#[case("ALTERNATIVE_TABLES_DIRECTORY")]
#[case("VTPR_UNIFAC_PATH")]
fn set_config_option_path_buf(
    #[case] key: impl AsRef<str>,
    #[values(None, Some(PathBuf::from("foo/bar")))] value: Option<PathBuf>,
) {
    // Given
    let value = value.as_ref();

    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert!(res.is_ok());
}

#[rstest]
fn set_config_nonexistent_key(
    #[values("THIS_KEY_DOES_NOT_EXIST", "THIS_ONE_TOO", "AND_THIS_ONE_TOO")] key: &str,
    #[values(true, false, 42.0, Path::new("foo/bar"))] value: impl Into<ConfigValue<'static>>,
) {
    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert!(res.is_ok()); // CoolProp ignores nonexistent keys
}

#[test]
fn set_config_interior_nul_key() {
    // When
    let res = CoolProp::set_config("LIST_STRING_DELIMITER\0", ',').unwrap_err();

    // Then
    assert_eq!(res, CoolPropError::InteriorNul { arg: "key", pos: 21 });
}

#[test]
fn set_config_interior_nul_char() {
    // When
    let res = CoolProp::set_config("LIST_STRING_DELIMITER", '\0').unwrap_err();

    // Then
    assert_eq!(res, CoolPropError::InteriorNul { arg: "value", pos: 0 });
}

#[test]
fn set_config_interior_nul_path() {
    // When
    let res =
        CoolProp::set_config("ALTERNATIVE_TABLES_DIRECTORY", Path::new("foo\0bar")).unwrap_err();

    // Then
    assert_eq!(res, CoolPropError::InteriorNul { arg: "value", pos: 3 });
}

#[rstest]
#[case(MaxTableDirSizeInGb, "MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB")]
#[case("MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB", "MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB")]
#[case("  MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB  ", "MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB")]
#[case("DONT_CHECK_PROPERTY_LIMITS", "DONT_CHECK_PROPERTY_LIMITS")]
#[case("NON_EXISTING_KEY", "NON_EXISTING_KEY")]
fn set_config_non_finite_float(
    #[case] key: impl AsRef<str>,
    #[case] expected_key: &str,
    #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
) {
    // When
    let res = CoolProp::set_config(key, value).unwrap_err();

    // Then
    assert_eq!(res, CoolPropError::NonFiniteConfigValue { key: expected_key.into() });
    assert_eq!(res.to_string(), format!("configuration value for `{expected_key}` must be finite"));
}
