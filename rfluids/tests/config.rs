use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, PoisonError},
};

use rfluids::{
    config::{self, Config, ConfigError},
    io::{ConfigKey, SubstanceParam},
    native::{CoolProp, CoolPropError},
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
fn set(new_cfg: Config) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // When
    let cfg = config::get();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 0);
    assert_eq!(cfg, Config::default());

    // When
    config::set(new_cfg.clone()).unwrap();
    let cfg = config::get();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 10);
    assert_eq!(cfg, new_cfg);

    // When
    config::reset();
    let cfg = config::get();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 0);
    assert_eq!(cfg, Config::default());
}

#[test]
fn set_full_replacement() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let initial = Config::builder()
        .enable_superancillaries(false)
        .alt_tables_path("path/to/tables")
        .list_punctuation(';')
        .build();
    config::set(initial).unwrap();

    // When
    config::set(Config::builder().debug_level(5).build()).unwrap();
    let cfg = config::get();

    // Then
    assert_eq!(cfg.debug_level, 5);
    assert_eq!(CoolProp::get_debug_level(), 5);
    assert!(cfg.enable_superancillaries);
    assert_eq!(cfg.alt_tables_path, None);
    assert_eq!(cfg.list_punctuation, ',');
    config::reset();
}

#[rstest]
fn set_non_finite_float(#[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();
    let before_debug = CoolProp::get_debug_level();
    let invalid =
        Config::builder().debug_level(10).enable_superancillaries(false).ru_codata(value).build();

    // When
    let res = config::set(invalid);

    // Then
    assert_eq!(res, Err(ConfigError::NonFiniteValue { key: ConfigKey::RUCodata }));
    assert_eq!(config::get(), before);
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
fn set_interior_nul_char(#[case] key: ConfigKey, #[case] invalid: Config) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();
    let before_debug = CoolProp::get_debug_level();

    // When
    let res = config::set(invalid);

    // Then
    assert_eq!(res, Err(ConfigError::InteriorNul { key, pos: 0 }));
    assert_eq!(config::get(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);
}

#[rstest]
fn set_interior_nul_path(new_cfg: Config) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();
    let before_debug = CoolProp::get_debug_level();
    let invalid = Config::builder()
        .debug_level(10)
        .enable_superancillaries(false)
        .alt_tables_path("foo\0bar")
        .build();

    // When
    let res = config::set(invalid);

    // Then
    assert_eq!(res, Err(ConfigError::InteriorNul { key: ConfigKey::AltTablesPath, pos: 3 }));
    assert_eq!(config::get(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);

    // Subsequent valid set and reset still succeed
    config::set(new_cfg.clone()).unwrap();
    assert_eq!(config::get(), new_cfg);
    config::reset();
    assert_eq!(config::get(), Config::default());
}

#[test]
fn update() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let initial =
        Config::builder().enable_superancillaries(false).alt_tables_path("path/to/tables").build();
    config::set(initial).unwrap();

    // When
    config::update(|cfg| {
        cfg.debug_level = 5;
        cfg.list_punctuation = ';';
    })
    .unwrap();
    let cfg = config::get();

    // Then
    assert!(!cfg.enable_superancillaries);
    assert_eq!(cfg.alt_tables_path, Some(PathBuf::from("path/to/tables")));
    assert_eq!(cfg.debug_level, 5);
    assert_eq!(CoolProp::get_debug_level(), 5);
    assert_eq!(cfg.list_punctuation, ';');
    config::reset();
}

#[rstest]
fn update_non_finite_float(#[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();
    let before_debug = CoolProp::get_debug_level();

    // When
    let res = config::update(|cfg| {
        cfg.debug_level = 10;
        cfg.enable_superancillaries = false;
        cfg.ru_codata = value;
    });

    // Then
    assert_eq!(res, Err(ConfigError::NonFiniteValue { key: ConfigKey::RUCodata }));
    assert_eq!(config::get(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);
}

#[rstest]
#[case(ConfigKey::FloatPunctuation, |cfg: &mut Config| cfg.float_punctuation = '\0')]
#[case(ConfigKey::ListPunctuation, |cfg: &mut Config| cfg.list_punctuation = '\0')]
fn update_interior_nul_char(#[case] key: ConfigKey, #[case] mutate: fn(&mut Config)) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();
    let before_debug = CoolProp::get_debug_level();

    // When
    let res = config::update(|cfg| {
        cfg.debug_level = 10;
        cfg.enable_superancillaries = false;
        mutate(cfg);
    });

    // Then
    assert_eq!(res, Err(ConfigError::InteriorNul { key, pos: 0 }));
    assert_eq!(config::get(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);
}

#[test]
fn update_interior_nul_path() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();
    let before_debug = CoolProp::get_debug_level();

    // When
    let res = config::update(|cfg| {
        cfg.debug_level = 10;
        cfg.enable_superancillaries = false;
        cfg.alt_tables_path = Some(PathBuf::from("foo\0bar"));
    });

    // Then
    assert_eq!(res, Err(ConfigError::InteriorNul { key: ConfigKey::AltTablesPath, pos: 3 }));
    assert_eq!(config::get(), before);
    assert_eq!(CoolProp::get_debug_level(), before_debug);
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
    assert!(!config::get().enable_superancillaries);

    // When
    config::reset();

    // Then
    assert!(config::get().enable_superancillaries);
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
    assert_eq!(config::get().max_table_dir_size_in_gb, 42.0);

    // When
    config::reset();

    // Then
    assert_eq!(config::get().max_table_dir_size_in_gb, Config::default().max_table_dir_size_in_gb);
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
    assert_eq!(config::get().list_punctuation, ';');

    // When
    config::reset();

    // Then
    assert_eq!(config::get().list_punctuation, ',');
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
    assert_eq!(config::get().alt_tables_path, Some(PathBuf::from("path/to/tables")));

    // When
    CoolProp::set_config(key, Option::<&Path>::None).unwrap();

    // Then
    assert_eq!(config::get().alt_tables_path, None);
}

#[rstest]
#[case("NON_EXISTING_KEY")]
#[case("EnableSuperancillaries")]
#[case("enable_superancillaries")]
fn native_set_config_unmatched_key(#[case] key: &str) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();

    // When
    CoolProp::set_config(key, false).unwrap();

    // Then
    assert_eq!(config::get(), before);
}

#[test]
fn native_set_config_invalid_value() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();

    // When
    let res = CoolProp::set_config(ConfigKey::DontCheckPropLimits, 'y');

    // Then
    assert!(res.is_err());
    assert_eq!(config::get(), before);
}

#[rstest]
#[case(ConfigKey::MaxTableDirSizeInGb)]
#[case("MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB")]
fn native_set_config_non_finite_float(
    #[case] key: impl AsRef<str>,
    #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
) {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let before = config::get();

    // When
    let res = CoolProp::set_config(key, value);

    // Then
    assert_eq!(
        res,
        Err(CoolPropError::NonFiniteConfigValue {
            key: "MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB".into(),
        })
    );
    assert_eq!(config::get(), before);
    assert!(config::update(|cfg| cfg.debug_level = 1).is_ok());
    config::reset();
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
    assert_eq!(config::get().debug_level, expected);

    // When
    config::reset();

    // Then
    assert_eq!(CoolProp::get_debug_level(), 0);
    assert_eq!(config::get().debug_level, 0);
}

#[test]
fn native_list_punctuation_aliases() {
    let _guard = CONFIG_TEST_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    config::reset();

    // Given
    let sut = Substance::from(Pure::PropyleneGlycol);
    let expected = vec!["1,2-Propanediol", "PROPYLENEGLYCOL", "PGLYCOL", "PG"]; // cspell: disable-line

    // When
    CoolProp::set_config(ConfigKey::ListPunctuation, ';').unwrap();
    let raw_semicolon =
        CoolProp::get_substance_param(Pure::PropyleneGlycol, SubstanceParam::Aliases);
    let bar_semicolon =
        CoolProp::get_substance_param(Pure::PropyleneGlycol, SubstanceParam::AliasesBar);
    let aliases_semicolon = sut.aliases();
    config::reset();
    let raw_comma = CoolProp::get_substance_param(Pure::PropyleneGlycol, SubstanceParam::Aliases);
    let bar_comma =
        CoolProp::get_substance_param(Pure::PropyleneGlycol, SubstanceParam::AliasesBar);
    let aliases_comma = sut.aliases();

    // Then
    assert_eq!(raw_semicolon.as_deref(), Some("1,2-Propanediol;PROPYLENEGLYCOL;PGLYCOL;PG")); // cspell: disable-line
    assert_eq!(raw_comma.as_deref(), Some("1,2-Propanediol,PROPYLENEGLYCOL,PGLYCOL,PG")); // cspell: disable-line
    assert_eq!(bar_semicolon.as_deref(), Some("1,2-Propanediol|PROPYLENEGLYCOL|PGLYCOL|PG")); // cspell: disable-line
    assert_eq!(bar_comma, bar_semicolon);
    assert_eq!(aliases_semicolon, expected);
    assert_eq!(aliases_comma, expected);
}

const ENV_CHILD_MARKER: &str = "RFLUIDS_CONFIG_ENV_CHILD";
const WATER_ALIASES_COMMA: &str = "water,WATER,H2O,h2o,R718";
const WATER_ALIASES_SEMICOLON: &str = "water;WATER;H2O;h2o;R718";

fn run_in_env_child(test_name: &str) {
    let exe = env::current_exe().expect("test binary path should be available");
    let output = Command::new(exe)
        .args(["--exact", test_name, "--nocapture"])
        .env("COOLPROP_LIST_STRING_DELIMITER", ";")
        .env(ENV_CHILD_MARKER, "1")
        .output()
        .expect("child test process should spawn");
    assert!(
        output.status.success(),
        "child test `{test_name}` failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

#[test]
fn get_with_env_var() {
    if env::var_os(ENV_CHILD_MARKER).is_none() {
        run_in_env_child("get_with_env_var");
        return;
    }

    // When
    let raw_aliases = CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases);
    let water_aliases = Pure::Water.aliases();
    let pg_aliases = Pure::PropyleneGlycol.aliases();
    let cfg = config::get();

    // Then
    assert_eq!(raw_aliases.as_deref(), Some(WATER_ALIASES_SEMICOLON));
    assert_eq!(water_aliases, vec!["water", "WATER", "H2O", "h2o", "R718"]);
    assert_eq!(pg_aliases, vec!["1,2-Propanediol", "PROPYLENEGLYCOL", "PGLYCOL", "PG"]); // cspell: disable-line
    assert_eq!(cfg.list_punctuation, ',');
}

#[test]
fn set_with_env_var() {
    if env::var_os(ENV_CHILD_MARKER).is_none() {
        run_in_env_child("set_with_env_var");
        return;
    }

    // Given
    assert_eq!(
        CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases).as_deref(),
        Some(WATER_ALIASES_SEMICOLON)
    );
    assert_eq!(config::get().list_punctuation, ',');

    // When
    config::set(Config::default()).unwrap();
    let raw_aliases = CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases);
    let aliases = Pure::Water.aliases();

    // Then
    assert_eq!(raw_aliases.as_deref(), Some(WATER_ALIASES_COMMA));
    assert_eq!(aliases, vec!["water", "WATER", "H2O", "h2o", "R718"]);
}

#[test]
fn update_with_env_var() {
    if env::var_os(ENV_CHILD_MARKER).is_none() {
        run_in_env_child("update_with_env_var");
        return;
    }

    // Given
    assert_eq!(
        CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases).as_deref(),
        Some(WATER_ALIASES_SEMICOLON)
    );

    // When
    config::update(|cfg| {
        cfg.debug_level = 1;
        cfg.list_punctuation = ',';
    })
    .unwrap();
    let raw_aliases = CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases);

    // Then
    assert_eq!(CoolProp::get_debug_level(), 1);
    assert_eq!(config::get().debug_level, 1);
    assert_eq!(raw_aliases.as_deref(), Some(WATER_ALIASES_SEMICOLON));
}

#[test]
fn reset_with_env_var() {
    if env::var_os(ENV_CHILD_MARKER).is_none() {
        run_in_env_child("reset_with_env_var");
        return;
    }

    // Given
    assert_eq!(
        CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases).as_deref(),
        Some(WATER_ALIASES_SEMICOLON)
    );

    // When
    config::reset();
    let raw_aliases = CoolProp::get_substance_param(Pure::Water, SubstanceParam::Aliases);

    // Then
    assert_eq!(raw_aliases.as_deref(), Some(WATER_ALIASES_COMMA));
    assert_eq!(config::get(), Config::default());
}
