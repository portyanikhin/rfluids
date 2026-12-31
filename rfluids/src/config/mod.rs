//! Crate configuration.
//!
//! This module provides global configuration management for `CoolProp`.
//!
//! [`Config`] represents the configuration state that mirrors `CoolProp` configuration options.
//! Create new instances with [`Config::builder`], inspect the current configuration with [`get`],
//! replace it with [`set`], modify selected options in place with [`update`], and restore defaults
//! with [`reset`].
//!
//! `CoolProp` configuration is global. For predictable behavior, choose the desired
//! configuration during application startup, before running calculations. In typical
//! applications this means applying [`set`] or [`update`] once, or leaving the default
//! configuration as is.
//!
//! # [`serde`](https://crates.io/crates/serde) Support
//!
//! Enable the `serde` feature to add serialization and deserialization support for [`Config`].
//!
//! Add the feature from the command line:
//!
//! ```shell
//! cargo add rfluids --features serde
//! ```
//!
//! This allows direct serialization to TOML, YAML, JSON and other formats, as well as integration
//! with configuration management crates (e.g., [`config`](https://crates.io/crates/config),
//! [`figment`](https://crates.io/crates/figment), [`confy`](https://crates.io/crates/confy), etc.).
//!
//! ## Example
//!
//! Loading configuration with the [`config`](https://crates.io/crates/config) crate
//! (requires `serde` feature).
//!
//! For example, given the following file structure:
//!
//! ```text
//! my-app/
//! ├── config/
//! │   └── coolprop.toml
//! ├── src/
//! │   └── main.rs
//! ├── Cargo.lock
//! └── Cargo.toml
//! ```
//!
//! Configuration file `config/coolprop.toml`:
//!
//! ```toml
//! enable_superancillaries = false
//! alt_tables_path = "path/to/tables"
//! max_table_dir_size_in_gb = 42.0
//! save_raw_tables = true
//! list_punctuation = ';'
//! ```
//!
//! Application code in `src/main.rs`:
//!
//! ```ignore
//! use config::{Config, Environment, File};
//! use rfluids::config::Config as CoolPropConfig;
//!
//! fn main() {
//!     // Load from TOML file and environment variables
//!     let cfg_src = Config::builder()
//!         .add_source(File::with_name("config/coolprop"))
//!         .add_source(Environment::with_prefix("COOLPROP"))
//!         .build()
//!         .unwrap();
//!
//!     // Deserialize into configuration
//!     let cfg: CoolPropConfig = cfg_src.try_deserialize().unwrap();
//!     println!("Loaded configuration: {cfg:#?}");
//!
//!     // Apply loaded configuration
//!     rfluids::config::set(cfg).unwrap();
//! }
//! ```
//!
//! # Environment Variables
//!
//! `CoolProp` reads `COOLPROP_<KEY>` environment variables (for example,
//! `COOLPROP_ENABLE_SUPERANCILLARIES` or `COOLPROP_LIST_STRING_DELIMITER`) once when the native
//! library is first initialized.
//!
//! Because the official `CoolProp` C ABI does not expose getters for configuration values,
//! `rfluids` initializes its cached [`Config`] state with [`Config::default`] and cannot observe
//! options loaded externally from `COOLPROP_*` environment variables:
//!
//! - [`get`] reflects only the state tracked by `rfluids` (defaults plus changes made through
//!   [`set`], [`update`], [`reset`], [`CoolProp::set_config`], and [`CoolProp::set_debug_level`]),
//!   not values loaded by `CoolProp` from `COOLPROP_*` environment variables.
//! - [`update`] pushes only fields that differ from the tracked [`Config`] state, leaving untouched
//!   options in `CoolProp` (including any loaded from `COOLPROP_*` environment variables)
//!   unchanged. Assigning a field in [`update`] to a value that already matches the tracked state
//!   will not overwrite an environment-configured value in `CoolProp`.
//! - [`set`] unconditionally applies every field of the provided [`Config`] to `CoolProp`,
//!   overriding any `COOLPROP_*` environment variables represented by [`Config`] and synchronizing
//!   `rfluids` with `CoolProp`.
//! - [`reset`] unconditionally reapplies all default values of [`Config`] to `CoolProp`, likewise
//!   overriding any `COOLPROP_*` environment variables represented by [`Config`].
//!
//! For full synchronization between `CoolProp` and [`get`], apply configuration through [`set`]
//! or call [`reset`] during startup instead of relying on `COOLPROP_*` environment variables.
//!
//! # `SVDSBTL` Sampling Threads
//!
//! The official `CoolProp` C ABI does not expose a setter for integer configuration values, so
//! `SVDSBTL_SAMPLING_THREADS` is not represented by [`Config`]. To change it, set the
//! `COOLPROP_SVDSBTL_SAMPLING_THREADS` environment variable before the native library is first
//! loaded.

mod declare;

use std::{
    path::{Path, PathBuf},
    sync::{LazyLock, PoisonError, RwLock},
};

use declare::declare_config;

use crate::{
    io::{ConfigKey, ConfigValue},
    native::{self, CoolProp, CoolPropError},
};

static CONFIG: LazyLock<RwLock<Config>> = LazyLock::new(|| RwLock::new(Config::default()));

declare_config! {
    @custom {
        /// `CoolProp` debug level.
        ///
        /// The debug level controls the verbosity of debugging output from `CoolProp`.
        /// Valid range is `0-10`:
        ///
        /// - `0` -- debugging output is disabled
        /// - `> 0` -- debugging output is enabled, with larger values producing more verbose output
        ///
        /// **Default:** `0`
        pub debug_level: u8 = 0 => (get: CoolProp::get_debug_level, set: native::set_debug_level),
    }

    /// If `true`, evaluation of the stability of critical point will be skipped and point will be
    /// assumed to be stable.
    ///
    /// **Default:** `false`
    pub assume_critical_point_is_stable: bool = false => AssumeCriticalPointIsStable,

    /// if `true`, any temperature within `1 uK` of the critical temperature will be considered to
    /// be **AT** the critical point.
    ///
    /// **Default:** `true`
    pub critical_within_1uk: bool = true => CriticalWithin1Uk,

    /// If `true`, when possible, `CoolProp` will skip checking whether values are inside the
    /// property limits.
    ///
    /// **Default:** `false`
    pub dont_check_prop_limits: bool = false => DontCheckPropLimits,

    /// If `true`, the critical splines will be used in the near-vicinity of the critical point.
    ///
    /// **Default:** `true`
    pub enable_critical_splines: bool = true => EnableCriticalSplines,

    /// if `true`, the superancillary functions will be used for VLE of pure fluids.
    ///
    /// **Default:** `true`
    pub enable_superancillaries: bool = true => EnableSuperancillaries,

    /// If `true`, when doing water-based mixture dewpoint calculations, use Henry’s Law to
    /// generate guesses for liquid-phase composition.
    ///
    /// **Default:** `false`
    pub henrys_law_to_generate_vle_guesses: bool = false => HenrysLawToGenerateVleGuesses,

    /// If `true`, for mixtures, the molar gas constant _(R)_ will be set to the CODATA value.
    ///
    /// **Default:** `true`
    pub normalize_gas_constants: bool = true => NormalizeGasConstants,

    /// If `true`, and a pair of binary interaction pairs to be added is already there, rather than
    /// not adding the binary interaction pair _(and probably throwing an exception)_, overwrite
    /// it.
    ///
    /// **Default:** `false`
    pub overwrite_binary_interaction: bool = false => OverwriteBinaryInteraction,

    /// if `true`, and a departure function to be added is already there, rather than not adding
    /// the departure function _(and probably throwing an exception)_, overwrite it.
    ///
    /// **Default:** `false`
    pub overwrite_departure_fn: bool = false => OverwriteDepartureFn,

    /// If `true`, and a substance is added to the substances library that is already there, rather
    /// than not adding the substance _(and probably throwing an exception)_, overwrite it.
    ///
    /// **Default:** `false`
    pub overwrite_substances: bool = false => OverwriteSubstances,

    /// Starting pressure in `Pa` for phase envelope construction.
    ///
    /// **Default:** `100.0`
    pub phase_envelope_start_pressure_pa: f64 = 100.0 => PhaseEnvelopeStartPressurePa,

    /// The value for the ideal gas constant in `J/mol/K` according to CODATA 2022. This value is
    /// used to harmonize all the ideal gas constants. This is especially important in the critical
    /// region.
    ///
    /// **Default:** `8.314_462_618_153_24`
    pub ru_codata: f64 = 8.314_462_618_153_24 => RUCodata,

    /// The minimal delta to be used in tracing out the spinodal; make sure that the EOS has a
    /// spinodal at this value of `delta=rho/rho_r`.
    ///
    /// **Default:** `0.5`
    pub spinodal_min_delta: f64 = 0.5 => SpinodalMinDelta,

    /// If `true`, calls to the vectorized versions of `PropsSI` use the previous state as guess
    /// value while looping over the input vectors, only makes sense when working with a single
    /// fluid and with points that are not too far from each other.
    ///
    /// **Default:** `false`
    pub use_guesses_in_props_si: bool = false => UseGuessesInPropsSi,

    /// An alternative path to be provided to the directory that contains `REFPROP`’s fluids and
    /// mixtures directories. If provided, the `SETPATH` function will be called with this
    /// directory prior to calling any `REFPROP` functions.
    ///
    /// **Default:** `None`
    pub alt_refprop_path: Option<PathBuf> => AltRefpropPath,

    /// An alternative path to the shared library file. If provided, it will be used to load
    /// `REFPROP`.
    ///
    /// **Default:** `None`
    pub alt_refprop_lib_path: Option<PathBuf> => AltRefpropLibPath,

    /// An alternative path to the `HMX.BNC` file. If provided, it will be passed into `REFPROP`’s
    /// `SETUP` or `SETMIX` routines.
    ///
    /// **Default:** `None`
    pub alt_refprop_hmx_bnc_path: Option<PathBuf> => AltRefpropHmxBncPath,

    /// If `true`, if the binary interaction parameters in `REFPROP` are estimated, throw an error
    /// rather than silently continuing.
    ///
    /// **Default:** `false`
    pub refprop_dont_estimate_interaction_params: bool = false =>
        RefpropDontEstimateInteractionParams,

    /// If `true`, if the binary interaction parameters in `REFPROP` are unable to be estimated,
    /// silently continue rather than failing.
    ///
    /// **Default:** `false`
    pub refprop_ignore_error_estimated_interaction_params: bool = false =>
        RefpropIgnoreErrorEstimatedInteractionParams,

    /// If `true`, rather than using the highly-accurate pure fluid equations of state, use the
    /// pure-fluid EOS from `GERG-2008`.
    ///
    /// **Default:** `false`
    pub refprop_use_gerg: bool = false => RefpropUseGerg,

    /// If `true`, rather than using the highly-accurate pure fluid equations of state, use the
    /// Peng-Robinson EOS.
    ///
    /// **Default:** `false`
    pub refprop_use_peng_robinson: bool = false => RefpropUsePengRobinson,

    /// If `true`, enables the `SVDSBTL` backend in the high-level `PropsSI` interface.
    ///
    /// Retaining an `AbstractState` is preferred because
    /// `PropsSI` reloads the SVD surfaces on every call.
    ///
    /// **Default:** `false`
    pub allow_svd_sbtl_in_props_si: bool = false => AllowSvdSbtlInPropsSi,

    /// Alternative root directory for the `SVDSBTL` on-disk cache.
    ///
    /// When unset, `${HOME}/.CoolProp/SVDTables` is used.
    ///
    /// **Default:** `None`
    pub alt_svd_tables_path: Option<PathBuf> => AltSvdTablesPath,

    /// If provided, this path will be the root directory for the tabular data. Otherwise,
    /// `${HOME}/.CoolProp/Tables` is used.
    ///
    /// **Default:** `None`
    pub alt_tables_path: Option<PathBuf> => AltTablesPath,

    /// The first character of this string will be used as the separator between the number
    /// fraction.
    ///
    /// **Default:** `'.'`
    pub float_punctuation: char = '.' => FloatPunctuation,

    /// The delimiter to be used when converting a list of strings to a string.
    ///
    /// **Default:** `','`
    pub list_punctuation: char = ',' => ListPunctuation,

    /// The maximum allowed size of the directory that is used to store tabular data.
    ///
    /// **Default:** `1.0`
    pub max_table_dir_size_in_gb: f64 = 1.0 => MaxTableDirSizeInGb,

    /// If `true`, the raw, uncompressed tables will also be written to file.
    ///
    /// **Default:** `false`
    pub save_raw_tables: bool = false => SaveRawTables,

    /// If `true`, the library will always be reloaded, no matter what is currently loaded.
    ///
    /// **Default:** `false`
    pub vtpr_always_reload_lib: bool = false => VtPrAlwaysReloadLib,

    /// The path to the directory containing the UNIFAC JSON files.
    ///
    /// **Default:** `None`
    pub vtpr_unifac_path: Option<PathBuf> => VtPrUnifacPath,
}

/// Returns a clone of the current crate configuration.
///
/// This function acquires a read lock on the global configuration state and returns
/// a clone of the current [`Config`].
///
/// Values loaded directly by `CoolProp` from `COOLPROP_*` environment variables at startup are
/// not reflected here until synchronized via [`set`], [`reset`], or
/// [`CoolProp::set_config`]. See [Environment Variables](crate::config#environment-variables)
/// for details.
///
/// # Examples
///
/// ```no_run
/// use rfluids::config;
///
/// let cfg = config::get();
/// println!("Current configuration: {cfg:#?}");
/// ```
#[must_use]
pub fn get() -> Config {
    CONFIG.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Replaces the entire crate configuration with `new`.
///
/// To construct a full configuration from defaults, use [`Config::builder`] (or deserialize via
/// `serde`). Note that any fields left at their defaults in `new` will reset previously changed
/// options back to defaults. To modify only selected fields on top of the current configuration,
/// use [`update`] instead.
///
/// All fields of `new` are validated before modifying `CoolProp` or the global configuration
/// state. If validation fails, no changes are applied.
///
/// Every field of `new` is applied unconditionally to the underlying `CoolProp` library
/// (overriding any `COOLPROP_*` environment variables represented by [`Config`]) and recorded in
/// the global state. See [Environment Variables](crate::config#environment-variables) for
/// details.
///
/// `CoolProp` configuration is global. For predictable behavior, call this function during
/// application startup, before running calculations, and avoid changing configuration while
/// calculations are already in progress.
///
/// # Errors
///
/// Returns a [`ConfigError`] if any floating-point field is not finite (`NaN`, `+inf`, or
/// `-inf`), if any character or path field contains an interior NUL byte, or if `CoolProp`
/// rejects a configuration value.
///
/// # Examples
///
/// ```no_run
/// use rfluids::config::{self, Config};
///
/// // Replace the entire configuration
/// let new_cfg = Config::builder()
///     .enable_critical_splines(false)
///     .enable_superancillaries(false)
///     .dont_check_prop_limits(true)
///     .build();
///
/// config::set(new_cfg)?;
/// # Ok::<(), rfluids::Error>(())
/// ```
///
/// # See Also
///
/// - [`update`]
/// - [`get`]
/// - [`reset`]
pub fn set(new: Config) -> Result<(), ConfigError> {
    let mut cfg = CONFIG.write().unwrap_or_else(PoisonError::into_inner);
    cfg.apply(new, true)
}

/// Updates selected options on top of the current crate configuration.
///
/// The closure `f` receives a mutable clone of the current [`Config`], leaving untouched fields
/// intact. All fields are validated after `f` returns and before modifying `CoolProp` or the
/// global configuration state. If validation fails (or `f` panics), no changes are applied.
///
/// Only fields that differ from the tracked [`Config`] state are sent to `CoolProp`; options
/// loaded externally from `COOLPROP_*` environment variables are preserved unless overwritten by
/// a differing value, [`set`], or [`reset`]. See
/// [Environment Variables](crate::config#environment-variables) for details.
///
/// `CoolProp` configuration is global. For predictable behavior, call this function during
/// application startup, before running calculations, and avoid changing configuration while
/// calculations are already in progress.
///
/// # Notes
///
/// `f` runs while holding the internal write lock on the global configuration state. Do not call
/// [`get`], [`set`], [`update`], [`reset`],
/// [`CoolProp::set_config`](crate::native::CoolProp::set_config), or
/// [`CoolProp::set_debug_level`](crate::native::CoolProp::set_debug_level) inside `f`, as doing so
/// will deadlock.
///
/// # Errors
///
/// Returns a [`ConfigError`] if any floating-point field is not finite (`NaN`, `+inf`, or
/// `-inf`), if any character or path field contains an interior NUL byte, or if `CoolProp`
/// rejects a configuration value.
///
/// # Examples
///
/// ```no_run
/// use rfluids::config;
///
/// // Modify only selected options while preserving existing settings
/// config::update(|cfg| {
///     cfg.enable_critical_splines = false;
///     cfg.dont_check_prop_limits = true;
/// })?;
/// # Ok::<(), rfluids::Error>(())
/// ```
///
/// # See Also
///
/// - [`set`]
/// - [`get`]
/// - [`reset`]
pub fn update(f: impl FnOnce(&mut Config)) -> Result<(), ConfigError> {
    let mut cfg = CONFIG.write().unwrap_or_else(PoisonError::into_inner);
    let mut next = cfg.clone();
    f(&mut next);
    cfg.apply(next, false)
}

/// Resets the crate configuration and `CoolProp` settings to their default values.
///
/// All default configuration options represented by [`Config`] are reapplied unconditionally to
/// `CoolProp`, overriding any `COOLPROP_*` environment variables (note that
/// `SVDSBTL_SAMPLING_THREADS` has no C ABI setter and is unaffected).
///
/// `CoolProp` configuration is global. For predictable behavior, reset configuration only before
/// running calculations, or as part of test setup/teardown when no calculations are running.
#[expect(clippy::missing_panics_doc, reason = "default configuration is always valid")]
pub fn reset() {
    set(Config::default()).expect("default configuration should be valid");
}

impl CoolProp {
    /// Sets the `CoolProp` debug level.
    ///
    /// Controls the verbosity of debugging output for subsequent `CoolProp` operations.
    ///
    /// # Arguments
    ///
    /// - `level` -- debug level to set (valid range: `0-10`, larger values produce more verbose
    ///   output)
    ///   - `0` -- disable debugging output
    ///   - `> 0` -- enable debugging output with corresponding verbosity level
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use rfluids::prelude::*;
    ///
    /// // Set maximum verbosity
    /// CoolProp::set_debug_level(10);
    /// assert_eq!(CoolProp::get_debug_level(), 10);
    ///
    /// // Disable debugging output
    /// CoolProp::set_debug_level(0);
    /// assert_eq!(CoolProp::get_debug_level(), 0);
    /// ```
    ///
    /// # Notes
    ///
    /// Changes made through this method are automatically synchronized with
    /// [`config::get`](crate::config::get).
    ///
    /// # See Also
    ///
    /// - [`CoolProp::get_debug_level`](Self::get_debug_level)
    /// - [`crate::config`]
    pub fn set_debug_level(level: u8) {
        let mut cfg = CONFIG.write().unwrap_or_else(PoisonError::into_inner);
        native::set_debug_level(level);
        cfg.debug_level = Self::get_debug_level();
    }

    /// Sets a configuration key-value pair in `CoolProp`.
    ///
    /// Configuration keys control various aspects of `CoolProp` behavior (e.g., path settings,
    /// `REFPROP` integration, calculation behavior, etc.).
    ///
    /// The `value` argument can accept owned values ([`bool`], [`f64`], [`char`]) which are copied,
    /// or borrowed optional path references ([`&Path`](std::path::Path),
    /// [`&PathBuf`](std::path::PathBuf), [`Option<&Path>`](std::path::Path),
    /// [`Option<&PathBuf>`](std::path::PathBuf)) which must remain valid for the duration of
    /// the call.
    ///
    /// # Arguments
    ///
    /// - `key` -- configuration key _(raw [`&str`](str) or [`ConfigKey`](crate::io::ConfigKey))_
    /// - `value` -- configuration value _([`bool`], [`f64`], [`char`], [`&Path`](std::path::Path),
    ///   [`&PathBuf`](std::path::PathBuf), [`Option<&Path>`](std::path::Path), or
    ///   [`Option<&PathBuf>`](std::path::PathBuf), automatically converted to [`ConfigValue`])_
    ///
    /// Known configuration keys:
    ///
    /// - **Calculation Behavior:**
    ///     - `"ASSUME_CRITICAL_POINT_STABLE"` -- if `true`, evaluation of the stability of critical
    ///       point will be skipped and point will be assumed to be stable. **Default:** `false`
    ///     - `"CRITICAL_SPLINES_ENABLED"` -- if `true`, the critical splines will be used in the
    ///       near-vicinity of the critical point. **Default:** `true`
    ///     - `"CRITICAL_WITHIN_1UK"` -- if `true`, any temperature within `1 uK` of the critical
    ///       temperature will be considered to be **AT** the critical point. **Default:** `true`
    ///     - `"DONT_CHECK_PROPERTY_LIMITS"` -- if `true`, when possible, `CoolProp` will skip
    ///       checking whether values are inside the property limits. **Default:** `false`
    ///     - `"ENABLE_SUPERANCILLARIES"` -- if `true`, the superancillary functions will be used
    ///       for VLE of pure fluids. **Default:** `true`
    ///     - `"HENRYS_LAW_TO_GENERATE_VLE_GUESSES"` -- if `true`, when doing water-based mixture
    ///       dewpoint calculations, use Henry’s Law to generate guesses for liquid-phase
    ///       composition. **Default:** `false`
    ///     - `"NORMALIZE_GAS_CONSTANTS"` -- if `true`, for mixtures, the molar gas constant _(R)_
    ///       will be set to the CODATA value. **Default:** `true`
    ///     - `"OVERWRITE_BINARY_INTERACTION"` -- if `true`, and a pair of binary interaction pairs
    ///       to be added is already there, rather than not adding the binary interaction pair _(and
    ///       probably throwing an exception)_, overwrite it. **Default:** `false`
    ///     - `"OVERWRITE_DEPARTURE_FUNCTION"` -- if `true`, and a departure function to be added is
    ///       already there, rather than not adding the departure function _(and probably throwing
    ///       an exception)_, overwrite it. **Default:** `false`
    ///     - `"OVERWRITE_FLUIDS"` -- if `true`, and a fluid is added to the fluids library that is
    ///       already there, rather than not adding the fluid _(and probably throwing an
    ///       exception)_, overwrite it. **Default:** `false`
    ///     - `"PHASE_ENVELOPE_STARTING_PRESSURE_PA"` -- starting pressure in `Pa` for phase
    ///       envelope construction. **Default:** `100.0`
    ///     - `"R_U_CODATA"` -- the value for the ideal gas constant in `J/mol/K` according to
    ///       CODATA 2022. This value is used to harmonize all the ideal gas constants. This is
    ///       especially important in the critical region. **Default:** `8.314_462_618_153_24`
    ///     - `"SPINODAL_MINIMUM_DELTA"` -- the minimal delta to be used in tracing out the
    ///       spinodal; make sure that the EOS has a spinodal at this value of `delta=rho/rho_r`.
    ///       **Default:** `0.5`
    ///     - `"USE_GUESSES_IN_PROPSSI"` -- if `true`, calls to the vectorized versions of `PropsSI`
    ///       use the previous state as guess value while looping over the input vectors, only makes
    ///       sense when working with a single fluid and with points that are not too far from each
    ///       other. **Default:** `false`
    ///
    /// - **`REFPROP` Integration:**
    ///     - `"ALTERNATIVE_REFPROP_PATH"` -- an alternative path to be provided to the directory
    ///       that contains `REFPROP`’s fluids and mixtures directories. If provided, the `SETPATH`
    ///       function will be called with this directory prior to calling any `REFPROP` functions.
    ///       **Default:** `None`
    ///     - `"ALTERNATIVE_REFPROP_LIBRARY_PATH"` -- an alternative path to the shared library
    ///       file. If provided, it will be used to load `REFPROP`. **Default:** `None`
    ///     - `"ALTERNATIVE_REFPROP_HMX_BNC_PATH"` -- an alternative path to the `HMX.BNC` file. If
    ///       provided, it will be passed into `REFPROP`’s `SETUP` or `SETMIX` routines. _Default:
    ///       `None`
    ///     - `"REFPROP_DONT_ESTIMATE_INTERACTION_PARAMETERS"` --  if `true`, if the binary
    ///       interaction parameters in `REFPROP` are estimated, throw an error rather than silently
    ///       continuing. **Default:** `false`
    ///     - `"REFPROP_IGNORE_ERROR_ESTIMATED_INTERACTION_PARAMETERS"` -- if `true`, if the binary
    ///       interaction parameters in `REFPROP` are unable to be estimated, silently continue
    ///       rather than failing. **Default:** `false`
    ///     - `"REFPROP_USE_GERG"` -- if `true`, rather than using the highly-accurate pure fluid
    ///       equations of state, use the pure-fluid EOS from `GERG-2008`. **Default:** `false`
    ///     - `"REFPROP_USE_PENGROBINSON"` --  if `true`, rather than using the highly-accurate pure
    ///       fluid equations of state, use the Peng-Robinson EOS. **Default:** `false`
    ///
    /// - **Miscellaneous:**
    ///     - `"ALLOW_SVDSBTL_IN_PROPSSI"` -- if `true`, enables the `SVDSBTL` backend in the
    ///       high-level `PropsSI` interface. Retaining an `AbstractState` is preferred because
    ///       `PropsSI` reloads the SVD surfaces on every call. **Default:** `false`
    ///     - `"ALTERNATIVE_SVDTABLES_DIRECTORY"` -- alternative root directory for the `SVDSBTL`
    ///       on-disk cache. When unset, `${HOME}/.CoolProp/SVDTables` is used. **Default:** `None`
    ///     - `"ALTERNATIVE_TABLES_DIRECTORY"` -- if provided, this path will be the root directory
    ///       for the tabular data. Otherwise, `${HOME}/.CoolProp/Tables` is used. **Default:**
    ///       `None`
    ///     - `"FLOAT_PUNCTUATION"` -- the delimiter to be used as the separator between the number
    ///       fraction. **Default:** `'.'`
    ///     - `"LIST_STRING_DELIMITER"` -- the delimiter to be used when converting a list of
    ///       strings to a string. **Default:** `','`
    ///     - `"MAXIMUM_TABLE_DIRECTORY_SIZE_IN_GB"` -- the maximum allowed size of the directory
    ///       that is used to store tabular data. **Default:** `1.0`
    ///     - `"SAVE_RAW_TABLES"` -- if `true`, the raw, uncompressed tables will also be written to
    ///       file. **Default:** `false`
    ///     - `"VTPR_ALWAYS_RELOAD_LIBRARY"` -- if `true`, the library will always be reloaded, no
    ///       matter what is currently loaded. **Default:** `false`
    ///     - `"VTPR_UNIFAC_PATH"` -- the path to the directory containing the UNIFAC JSON files.
    ///       **Default:** `None`
    ///
    /// # Errors
    ///
    /// Returns a [`CoolPropError`](crate::native::CoolPropError) if `key` or `value`
    /// contains an interior NUL byte, if a floating-point `value` is not finite
    /// (`NaN`, `+inf`, or `-inf`), or if `CoolProp` rejects the configuration value.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::path::Path;
    ///
    /// use rfluids::prelude::*;
    ///
    /// // Set configuration values of different types
    /// assert!(CoolProp::set_config("DONT_CHECK_PROPERTY_LIMITS", true).is_ok());
    /// assert!(CoolProp::set_config("PHASE_ENVELOPE_STARTING_PRESSURE_PA", 1e5).is_ok());
    /// assert!(CoolProp::set_config("LIST_STRING_DELIMITER", ';').is_ok());
    /// assert!(
    ///     CoolProp::set_config("ALTERNATIVE_REFPROP_PATH", Path::new("/path/to/refprop")).is_ok()
    /// );
    ///
    /// // Attempt to set invalid configuration values
    /// assert!(CoolProp::set_config("DONT_CHECK_PROPERTY_LIMITS", 'y').is_err());
    /// assert!(CoolProp::set_config("PHASE_ENVELOPE_STARTING_PRESSURE_PA", '0').is_err());
    /// assert!(CoolProp::set_config("PHASE_ENVELOPE_STARTING_PRESSURE_PA", f64::NAN).is_err());
    /// assert!(CoolProp::set_config("LIST_STRING_DELIMITER", 42.0).is_err());
    /// assert!(CoolProp::set_config("ALTERNATIVE_REFPROP_PATH", true).is_err());
    ///
    /// // Attempt to set non-existing configuration key.
    /// // CoolProp ignores nonexistent keys
    /// assert!(CoolProp::set_config("NON_EXISTING_KEY", false).is_ok());
    /// ```
    ///
    /// # Notes
    ///
    /// - Configuration variables can also be set via environment variables by prefixing the key
    ///   name with `COOLPROP_` _(e.g., `COOLPROP_DONT_CHECK_PROPERTY_LIMITS`)_. `CoolProp` reads
    ///   these once on initial load, and they are not reflected in
    ///   [`config::get`](crate::config::get); see
    ///   [`crate::config#environment-variables`](crate::config#environment-variables)
    /// - Configuration changes affect all subsequent `CoolProp` operations
    /// - Changes to canonical `CoolProp` keys are automatically synchronized with
    ///   [`config::get`](crate::config::get)
    /// - The integer `SVDSBTL_SAMPLING_THREADS` has no setter in the official C ABI. Set
    ///   `COOLPROP_SVDSBTL_SAMPLING_THREADS` before the native library is first loaded instead
    ///
    /// # See Also
    ///
    /// - [`CoolProp` Configuration](https://coolprop.org/coolprop/Configuration.html)
    /// - [`CoolPropLib.h` Reference](https://coolprop.org/_static/doxygen/html/_cool_prop_2_cool_prop_lib_8h.html)
    /// - [`ConfigKey`](crate::io::ConfigKey)
    /// - [`ConfigValue`]
    /// - [`crate::config`]
    pub fn set_config<'a>(
        key: impl AsRef<str>,
        value: impl Into<ConfigValue<'a>>,
    ) -> native::Result<()> {
        set_config(key.as_ref().trim(), &value.into())
    }
}

fn set_config(key: &str, value: &ConfigValue<'_>) -> native::Result<()> {
    let mut cfg = CONFIG.write().unwrap_or_else(PoisonError::into_inner);
    native::set_config(key, value)?;
    cfg.sync_field(key, value);
    Ok(())
}

/// Error during [`set`] or [`update`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// Floating-point configuration value is not finite (`NaN`, `+inf`, or `-inf`).
    #[error("configuration value for `{key:?}` must be finite")]
    NonFiniteValue {
        /// Configuration key whose value is invalid.
        key: ConfigKey,
    },

    /// Configuration value contains an interior NUL byte.
    #[error(
        "configuration value for `{key:?}` contains an interior NUL byte at byte position {pos}"
    )]
    InteriorNul {
        /// Configuration key whose value is invalid.
        key: ConfigKey,
        /// Byte position of the interior NUL byte.
        pos: usize,
    },

    /// Failed to apply a configuration value in `CoolProp`.
    #[error("failed to apply configuration value for `{key:?}`: {source}")]
    UpdateFailed {
        /// Configuration key whose value could not be applied.
        key: ConfigKey,
        /// Underlying `CoolProp` error.
        #[source]
        source: CoolPropError,
    },
}

trait FromConfigValue: Sized {
    fn from_config_value(value: &ConfigValue<'_>) -> Option<Self>;
}

impl FromConfigValue for bool {
    fn from_config_value(value: &ConfigValue<'_>) -> Option<Self> {
        match value {
            ConfigValue::Bool(val) => Some(*val),
            _ => None,
        }
    }
}

impl FromConfigValue for f64 {
    fn from_config_value(value: &ConfigValue<'_>) -> Option<Self> {
        match value {
            ConfigValue::Float(val) => Some(*val),
            _ => None,
        }
    }
}

impl FromConfigValue for char {
    fn from_config_value(value: &ConfigValue<'_>) -> Option<Self> {
        match value {
            ConfigValue::Char(val) => Some(*val),
            _ => None,
        }
    }
}

impl FromConfigValue for Option<PathBuf> {
    fn from_config_value(value: &ConfigValue<'_>) -> Option<Self> {
        match value {
            ConfigValue::OptionPath(path) => Some(path.map(Path::to_path_buf)),
            _ => None,
        }
    }
}

fn validate_value(key: ConfigKey, value: &ConfigValue<'_>) -> Result<(), ConfigError> {
    match value {
        ConfigValue::Float(val) if !val.is_finite() => Err(ConfigError::NonFiniteValue { key }),
        ConfigValue::Char('\0') => Err(ConfigError::InteriorNul { key, pos: 0 }),
        ConfigValue::OptionPath(Some(path)) => {
            if let Some(pos) = path.to_string_lossy().as_bytes().iter().position(|&b| b == 0) {
                return Err(ConfigError::InteriorNul { key, pos });
            }
            Ok(())
        }
        ConfigValue::Bool(_)
        | ConfigValue::Float(_)
        | ConfigValue::Char(_)
        | ConfigValue::OptionPath(None) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;

    #[test]
    fn validate_default() {
        // Given
        let sut = Config::default();

        // When
        let res = sut.validate();

        // Then
        assert!(res.is_ok());
    }

    #[test]
    fn validate_valid_paths() {
        // Given
        let sut = Config::builder()
            .alt_refprop_path("path/to/refprop")
            .alt_refprop_lib_path("path/to/refprop/lib")
            .alt_refprop_hmx_bnc_path("path/to/refprop/hmx.bnc")
            .alt_svd_tables_path("path/to/svd/tables")
            .alt_tables_path("path/to/tables")
            .vtpr_unifac_path("path/to/unifac/json")
            .build();

        // When
        let res = sut.validate();

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    #[case(ConfigKey::PhaseEnvelopeStartPressurePa, |v| {
        Config::builder().phase_envelope_start_pressure_pa(v).build()
    })]
    #[case(ConfigKey::RUCodata, |v| Config::builder().ru_codata(v).build())]
    #[case(ConfigKey::SpinodalMinDelta, |v| Config::builder().spinodal_min_delta(v).build())]
    #[case(ConfigKey::MaxTableDirSizeInGb, |v| {
        Config::builder().max_table_dir_size_in_gb(v).build()
    })]
    fn validate_non_finite_float(
        #[case] key: ConfigKey,
        #[case] make_cfg: fn(f64) -> Config,
        #[values(f64::NAN, f64::INFINITY, f64::NEG_INFINITY)] value: f64,
    ) {
        // Given
        let sut = make_cfg(value);

        // When
        let res = sut.validate();

        // Then
        assert_eq!(res, Err(ConfigError::NonFiniteValue { key }));
    }

    #[rstest]
    #[case(ConfigKey::FloatPunctuation, Config::builder().float_punctuation('\0').build())]
    #[case(ConfigKey::ListPunctuation, Config::builder().list_punctuation('\0').build())]
    fn validate_interior_nul_char(#[case] key: ConfigKey, #[case] sut: Config) {
        // When
        let res = sut.validate();

        // Then
        assert_eq!(res, Err(ConfigError::InteriorNul { key, pos: 0 }));
    }

    #[rstest]
    #[case(ConfigKey::AltRefpropPath, |p: &str| Config::builder().alt_refprop_path(p).build())]
    #[case(ConfigKey::AltRefpropLibPath, |p: &str| {
        Config::builder().alt_refprop_lib_path(p).build()
    })]
    #[case(ConfigKey::AltRefpropHmxBncPath, |p: &str| {
        Config::builder().alt_refprop_hmx_bnc_path(p).build()
    })]
    #[case(ConfigKey::AltSvdTablesPath, |p: &str| {
        Config::builder().alt_svd_tables_path(p).build()
    })]
    #[case(ConfigKey::AltTablesPath, |p: &str| Config::builder().alt_tables_path(p).build())]
    #[case(ConfigKey::VtPrUnifacPath, |p: &str| Config::builder().vtpr_unifac_path(p).build())]
    fn validate_interior_nul_path(
        #[case] key: ConfigKey,
        #[case] make_cfg: fn(&str) -> Config,
        #[values(("foo\0bar", 3), ("\0", 0))] path_and_pos: (&str, usize),
    ) {
        // Given
        let (path, pos) = path_and_pos;
        let sut = make_cfg(path);

        // When
        let res = sut.validate();

        // Then
        assert_eq!(res, Err(ConfigError::InteriorNul { key, pos }));
    }

    #[test]
    fn from_config_value() {
        // Given
        let path = Path::new("foo/bar");

        // When / Then
        assert_eq!(bool::from_config_value(&ConfigValue::Bool(true)), Some(true));
        assert_eq!(f64::from_config_value(&ConfigValue::Float(42.0)), Some(42.0));
        assert_eq!(char::from_config_value(&ConfigValue::Char(';')), Some(';'));
        assert_eq!(
            Option::<PathBuf>::from_config_value(&ConfigValue::OptionPath(Some(path))),
            Some(Some(PathBuf::from("foo/bar")))
        );
        assert_eq!(
            Option::<PathBuf>::from_config_value(&ConfigValue::OptionPath(None)),
            Some(None)
        );
    }

    #[test]
    fn from_config_value_mismatch() {
        // When / Then
        assert_eq!(bool::from_config_value(&ConfigValue::Float(1.0)), None);
        assert_eq!(f64::from_config_value(&ConfigValue::Bool(true)), None);
        assert_eq!(char::from_config_value(&ConfigValue::Bool(true)), None);
        assert_eq!(Option::<PathBuf>::from_config_value(&ConfigValue::Bool(true)), None);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde() {
        // Given
        let sut = Config::builder()
            .debug_level(3)
            .enable_superancillaries(false)
            .dont_check_prop_limits(true)
            .phase_envelope_start_pressure_pa(250.0)
            .max_table_dir_size_in_gb(4.5)
            .float_punctuation(',')
            .list_punctuation(';')
            .alt_tables_path("path/to/tables")
            .build();

        // When
        let json = serde_json::to_string(&sut).unwrap();
        let res: Config = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(res, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_partial() {
        // Given
        let json = r#"{"enable_superancillaries": false, "list_punctuation": ";"}"#;
        let expected =
            Config::builder().enable_superancillaries(false).list_punctuation(';').build();

        // When
        let res: Config = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_paths() {
        // Given
        let sut = Config::builder()
            .alt_refprop_path("path/to/refprop")
            .alt_svd_tables_path("path/to/svd/tables")
            .vtpr_unifac_path("path/to/unifac")
            .build();

        // When
        let json = serde_json::to_value(&sut).unwrap();
        let res: Config = serde_json::from_value(json.clone()).unwrap();

        // Then
        assert_eq!(json["alt_refprop_path"], "path/to/refprop");
        assert_eq!(json["alt_refprop_lib_path"], serde_json::Value::Null);
        assert_eq!(json["alt_svd_tables_path"], "path/to/svd/tables");
        assert_eq!(json["vtpr_unifac_path"], "path/to/unifac");
        assert_eq!(res, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_binary() {
        // Given
        let sut = Config::builder()
            .debug_level(3)
            .enable_superancillaries(false)
            .dont_check_prop_limits(true)
            .phase_envelope_start_pressure_pa(250.0)
            .max_table_dir_size_in_gb(4.5)
            .float_punctuation(',')
            .list_punctuation(';')
            .alt_tables_path("path/to/tables")
            .build();

        // When
        let bytes = postcard::to_allocvec(&sut).unwrap();
        let res: Config = postcard::from_bytes(&bytes).unwrap();

        // Then
        assert_eq!(res, sut);
    }
}
