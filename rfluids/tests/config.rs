use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use rfluids::{
    config::{self, Config, ConfigError},
    io::ConfigKey,
    native::CoolProp,
    substance::{Pure, Substance},
};
use rstest::*;

static CONFIG_TEST_LOCK: Mutex<()> = Mutex::new(());

#[fixture]
fn new_cfg() -> Config {
    Config::builder()
        .debug_level(10)
        .assume_critical_point_is_stable(true)
        .critical_within_1uk(false)
        .dont_check_prop_limits(true)
        .enable_critical_splines(false)
        .enable_superancillaries(false)
        .henrys_law_to_generate_vle_guesses(true)
        .normalize_gas_constants(false)
        .overwrite_binary_interaction(true)
        .overwrite_departure_fn(true)
        .overwrite_substances(true)
        .phase_envelope_start_pressure_pa(42.0)
        .ru_codata(8.314)
        .spinodal_min_delta(1.0)
        .use_guesses_in_props_si(true)
        .alt_refprop_path("path/to/refprop")
        .alt_refprop_lib_path("path/to/refprop/lib")
        .alt_refprop_hmx_bnc_path("path/to/refprop/hmx.bnc")
        .refprop_dont_estimate_interaction_params(true)
        .refprop_ignore_error_estimated_interaction_params(true)
        .refprop_use_gerg(true)
        .refprop_use_peng_robinson(true)
        .allow_svd_sbtl_in_props_si(true)
        .alt_svd_tables_path("path/to/svd/tables")
        .alt_tables_path("path/to/tables")
        .float_punctuation(',')
        .list_punctuation(';')
        .max_table_dir_size_in_gb(42.0)
        .save_raw_tables(true)
        .vtpr_always_reload_lib(true)
        .vtpr_unifac_path("path/to/unifac/json")
        .build()
}

#[rstest]
fn config_management(new_cfg: Config) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    // When
    let cfg = config::read();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 0);
    assert_eq!(cfg, Config::default());

    // When
    config::update(new_cfg.clone()).unwrap();
    let cfg = config::read();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 10);
    assert_eq!(cfg, new_cfg);

    // When
    config::reset();
    let cfg = config::read();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 0);
    assert_eq!(cfg, Config::default());
}

#[rstest]
fn update_non_finite_float(#[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    // Given
    let before = config::read();
    let before_debug = CoolProp::get_debug_level();
    let invalid =
        Config::builder().debug_level(10).enable_superancillaries(false).ru_codata(value).build();

    // When
    let res = config::update(invalid);

    // Then
    assert_eq!(res, Err(ConfigError::NonFiniteValue { key: ConfigKey::RUCodata }));
    assert_eq!(config::read(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);
}

#[rstest]
#[case(
    ConfigKey::FloatPunctuation,
    Config::builder()
        .debug_level(10)
        .enable_superancillaries(false)
        .float_punctuation('\0')
        .build()
)]
#[case(
    ConfigKey::ListPunctuation,
    Config::builder()
        .debug_level(10)
        .enable_superancillaries(false)
        .list_punctuation('\0')
        .build()
)]
fn update_interior_nul_char(#[case] key: ConfigKey, #[case] invalid: Config) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    // Given
    let before = config::read();
    let before_debug = CoolProp::get_debug_level();

    // When
    let res = config::update(invalid);

    // Then
    assert_eq!(res, Err(ConfigError::InteriorNul { key, pos: 0 }));
    assert_eq!(config::read(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);
}

#[rstest]
fn update_interior_nul_path(new_cfg: Config) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);

    // Given
    let before = config::read();
    let before_debug = CoolProp::get_debug_level();
    let invalid = Config::builder()
        .debug_level(10)
        .enable_superancillaries(false)
        .alt_tables_path("foo\0bar")
        .build();

    // When
    let res = config::update(invalid);

    // Then
    assert_eq!(res, Err(ConfigError::InteriorNul { key: ConfigKey::AltTablesPath, pos: 3 }));
    assert_eq!(config::read(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);

    // Subsequent valid updates and reset still succeed
    config::update(new_cfg.clone()).unwrap();
    assert_eq!(config::read(), new_cfg);
    config::reset();
    assert_eq!(config::read(), Config::default());
}

#[rstest]
#[case(ConfigKey::EnableSuperancillaries)]
#[case("ENABLE_SUPERANCILLARIES")]
fn native_set_config_bool(#[case] key: impl AsRef<str>) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // When
    CoolProp::set_config(key, false).unwrap();

    // Then
    assert!(!config::read().enable_superancillaries);

    // When
    config::reset();

    // Then
    assert!(config::read().enable_superancillaries);
}

#[rstest]
#[case(ConfigKey::MaxTableDirSizeInGb)]
#[case("MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB")]
fn native_set_config_float(#[case] key: impl AsRef<str>) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // When
    CoolProp::set_config(key, 42.0).unwrap();

    // Then
    assert_eq!(config::read().max_table_dir_size_in_gb, 42.0);

    // When
    config::reset();

    // Then
    assert_eq!(config::read().max_table_dir_size_in_gb, Config::default().max_table_dir_size_in_gb);
}

#[rstest]
#[case(ConfigKey::ListPunctuation)]
#[case("LIST_STRING_DELIMITER")]
fn native_set_config_char(#[case] key: impl AsRef<str>) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // When
    CoolProp::set_config(key, ';').unwrap();

    // Then
    assert_eq!(config::read().list_punctuation, ';');

    // When
    config::reset();

    // Then
    assert_eq!(config::read().list_punctuation, ',');
}

#[rstest]
#[case(ConfigKey::AltTablesPath)]
#[case("ALTERNATIVE_TABLES_DIRECTORY")]
fn native_set_config_option_path(#[case] key: impl AsRef<str> + Clone) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // When
    CoolProp::set_config(key.clone(), Path::new("path/to/tables")).unwrap();

    // Then
    assert_eq!(config::read().alt_tables_path, Some(PathBuf::from("path/to/tables")));

    // When
    CoolProp::set_config(key, Option::<&Path>::None).unwrap();

    // Then
    assert_eq!(config::read().alt_tables_path, None);
}

#[rstest]
#[case("NON_EXISTING_KEY")]
#[case("EnableSuperancillaries")]
#[case("enable_superancillaries")]
fn native_set_config_unmatched_key(#[case] key: &str) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::read();

    // When
    CoolProp::set_config(key, false).unwrap();

    // Then
    assert_eq!(config::read(), before);
}

#[test]
fn native_set_config_invalid_value() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::read();

    // When
    let res = CoolProp::set_config(ConfigKey::DontCheckPropLimits, 'y');

    // Then
    assert!(res.is_err());
    assert_eq!(config::read(), before);
}

#[rstest]
#[case(5, 5)]
#[case(42, 10)]
fn native_set_debug_level(#[case] input: u8, #[case] expected: u8) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // When
    CoolProp::set_debug_level(input);

    // Then
    assert_eq!(CoolProp::get_debug_level(), expected);
    assert_eq!(config::read().debug_level, expected);

    // When
    config::reset();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 0);
    assert_eq!(config::read().debug_level, 0);
}

#[test]
fn native_list_punctuation_aliases() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let sut = Substance::from(Pure::Water);
    let expected = vec!["water", "WATER", "H2O", "h2o", "R718"];

    // When
    CoolProp::set_config(ConfigKey::ListPunctuation, ';').unwrap();
    let aliases_semicolon = sut.aliases();
    config::reset();
    let aliases_comma = sut.aliases();

    // Then
    assert_eq!(aliases_semicolon, expected);
    assert_eq!(aliases_comma, expected);
}
