use std::sync::{Mutex, PoisonError};

use rfluids::{
    config::{self, Config, ConfigError},
    io::ConfigKey,
    native::CoolProp,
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
