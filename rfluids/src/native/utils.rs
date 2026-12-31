use std::ffi::CString;

use coolprop_sys::{COOLPROP, ExclusiveAccess, bindings};

use super::{
    CoolProp, CoolPropError, Result,
    common::{StringBuffer, c_string, get_error},
};
use crate::io::ConfigValue;

const MIN_DEBUG_LEVEL: u8 = 0;
const MAX_DEBUG_LEVEL: u8 = 10;

impl CoolProp {
    /// Returns the current `CoolProp` debug level.
    ///
    /// The debug level controls the verbosity of debugging output from `CoolProp`.
    /// Valid range is `0-10`:
    ///
    /// - `0` -- debugging output is disabled
    /// - `> 0` -- debugging output is enabled, with larger values producing more verbose output
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use rfluids::prelude::*;
    ///
    /// // By default, debugging output is disabled
    /// let debug_level = CoolProp::get_debug_level();
    /// assert_eq!(debug_level, 0);
    /// ```
    ///
    /// # See Also
    ///
    /// - [`CoolProp::set_debug_level`](Self::set_debug_level)
    #[must_use]
    pub fn get_debug_level() -> u8 {
        let coolprop = COOLPROP.shared_access();
        let level = unsafe { coolprop.get_debug_level() };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to `MIN_DEBUG_LEVEL..=MAX_DEBUG_LEVEL` (0..=10)"
        )]
        let level = level.clamp(MIN_DEBUG_LEVEL.into(), MAX_DEBUG_LEVEL.into()) as u8;
        level
    }

    /// Returns a global string parameter from `CoolProp`.
    ///
    /// Returns [`None`] if the parameter key is invalid or the value could not be retrieved.
    ///
    /// # Arguments
    ///
    /// - `param` -- global parameter key _(raw [`&str`](str) or
    ///   [`GlobalParam`](crate::io::GlobalParam))_
    ///
    /// Known parameter keys:
    ///
    /// - `"version"` -- `CoolProp` library version
    /// - `"gitrevision"` -- `git` commit hash of the `CoolProp` build
    /// - `"HOME"` -- `CoolProp` home directory path
    /// - `"REFPROP_version"` -- `REFPROP` version, if available
    /// - `"errstring"` -- pending error message
    /// - `"warnstring"` -- pending warning message
    /// - `"fluids_list"` -- list of all available pure and pseudo-pure substances
    ///   _(comma-separated)_
    /// - `"incompressible_list_pure"` -- list of all available pure incompressible substances
    ///   _(comma-separated)_
    /// - `"incompressible_list_solution"` -- list of all available incompressible binary mixtures
    ///   _(comma-separated)_
    /// - `"predefined_mixtures"` -- list of all available predefined mixtures _(comma-separated)_
    /// - `"cubic_fluids_list"` -- list of all substances for which a cubic EOS is applicable
    ///   _(comma-separated)_
    /// - `"mixture_binary_pairs_list"` -- list of binary pairs for mixtures _(comma-separated)_
    /// - `"parameter_list"` -- list of all available fluid parameters _(comma-separated)_
    /// - `"cubic_fluids_schema"` -- JSON schema for substances with cubic EOS
    /// - `"pcsaft_fluids_schema"` -- JSON schema for substances with PC-SAFT EOS
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let coolprop_version = CoolProp::get_global_param("version");
    /// assert!(coolprop_version.is_some());
    /// ```
    ///
    /// # See Also
    ///
    /// - [CoolProp High-Level API](https://coolprop.org/coolprop/HighLevelAPI.html)
    /// - [`CoolPropLib.h` Reference](https://coolprop.org/_static/doxygen/html/_cool_prop_2_cool_prop_lib_8h.html)
    /// - [`GlobalParam`](crate::io::GlobalParam)
    #[must_use]
    pub fn get_global_param(param: impl AsRef<str>) -> Option<String> {
        get_global_param(param.as_ref())
    }

    /// Returns a string parameter for a specific substance from `CoolProp`.
    ///
    /// Returns [`None`] if the input is invalid or the value could not be retrieved.
    ///
    /// # Arguments
    ///
    /// - `composition_id` -- names of the substance components separated by the `&` symbol or just
    ///   a single substance name _(raw [`&str`](str) or
    ///   [`Substance::composition_id`](crate::substance::Substance::composition_id))_
    /// - `param` -- substance parameter key _(raw [`&str`](str) or
    ///   [`SubstanceParam`](crate::io::SubstanceParam))_
    ///
    /// Known parameter keys:
    ///
    /// - `"name"` -- substance name
    /// - `"aliases"` -- list of aliases for the substance _(delimited by
    ///   [`ConfigKey::ListPunctuation`](crate::io::ConfigKey::ListPunctuation), `','` by default)_
    /// - `"aliases_bar"` -- list of aliases for the substance _(pipe-separated, independent of
    ///   [`ConfigKey::ListPunctuation`](crate::io::ConfigKey::ListPunctuation))_
    /// - `"REFPROP_name"` -- substance name used in `REFPROP`
    /// - `"CAS"` -- Chemical Abstracts Service (CAS) registry number
    /// - `"InChI"` -- International Chemical Identifier
    /// - `"InChIKey"` -- hashed version of the International Chemical Identifier
    /// - `"CHEMSPIDER_ID"` -- [`ChemSpider`](https://www.chemspider.com/) identifier
    /// - `"SMILES"` -- Simplified Molecular Input Line Entry System (SMILES) string
    /// - `"ASHRAE34"` -- ASHRAE Standard 34 safety rating
    /// - `"2DPNG_URL"` -- URL to a `2D` molecular structure image
    /// - `"BibTeX-XXX"` -- BibTeX key, where `XXX` is one of the following:
    ///     - `EOS` -- equation of state reference
    ///     - `CP0` -- ideal gas specific heat equation reference
    ///     - `CONDUCTIVITY` -- thermal conductivity equation reference
    ///     - `MELTING_LINE` -- melting line equation reference
    ///     - `SURFACE_TENSION` -- surface tension equation reference
    ///     - `VISCOSITY` -- viscosity equation reference
    /// - `"pure"` -- `"true"` if the substance is pure, `"false"` otherwise
    /// - `"formula"` -- chemical formula of the substance in LaTeX form _(if available)_
    /// - `"JSON"` -- JSON representation of the substance metadata as stored in `CoolProp`
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water_formula = CoolProp::get_substance_param("Water", "formula");
    /// assert_eq!(water_formula, Some("H_{2}O_{1}".to_string()));
    /// ```
    ///
    /// # See Also
    ///
    /// - [CoolProp High-Level API](https://coolprop.org/coolprop/HighLevelAPI.html)
    /// - [Substance Information](https://coolprop.org/coolprop/HighLevelAPI.html#fluid-information)
    /// - [`CoolPropLib.h` Reference](https://coolprop.org/_static/doxygen/html/_cool_prop_2_cool_prop_lib_8h.html)
    /// - [`Pure`](crate::substance::Pure)
    /// - [`Substance`](crate::substance::Substance)
    /// - [`SubstanceParam`](crate::io::SubstanceParam)
    #[must_use]
    pub fn get_substance_param(
        composition_id: impl AsRef<str>,
        param: impl AsRef<str>,
    ) -> Option<String> {
        get_substance_param(composition_id.as_ref(), param.as_ref())
    }
}

fn get_global_param(param: &str) -> Option<String> {
    let param = param.trim();
    let is_pending_error = param == "errstring";
    let capacity = match param {
        "version" | "gitrevision" | "REFPROP_version" => 100,
        "errstring" | "warnstring" => 500,
        "HOME" => 4_096,
        _ => 30_000,
    };
    let param = CString::new(param).ok()?;
    let mut res = StringBuffer::with_capacity(capacity);
    let coolprop = COOLPROP.exclusive_access();
    let success = unsafe {
        coolprop.get_global_param_string(param.as_ptr(), res.as_mut_ptr(), res.capacity())
    } == 1;
    if !success && !is_pending_error {
        let _error = get_error(&coolprop);
    }
    let res: String = res.into();
    if !success || res.trim().is_empty() { None } else { Some(res) }
}

fn get_substance_param(composition_id: &str, param: &str) -> Option<String> {
    let composition_id = composition_id.trim();
    let param = param.trim();
    let capacity = match param {
        "pure" => 6,
        "InChIKey" | "INCHI_Key" | "INCHIKEY" => 30,
        "name" | "REFPROP_name" | "REFPROPName" | "REFPROPname" | "CAS" | "CAS_number"
        | "ASHRAE34" => 100,
        "JSON" => 500_000,
        _ => 500,
    };
    let composition_id = CString::new(composition_id).ok()?;
    let param = CString::new(param).ok()?;
    let get_param = |coolprop: &bindings::CoolProp| {
        let mut res = StringBuffer::with_capacity(capacity);
        let success = unsafe {
            coolprop.get_fluid_param_string(
                composition_id.as_ptr(),
                param.as_ptr(),
                res.as_mut_ptr(),
                res.capacity(),
            )
        } == 1;
        (success, res)
    };
    let (success, res) = {
        let coolprop = COOLPROP.shared_access();
        get_param(&coolprop)
    };
    if !success {
        let coolprop = COOLPROP.exclusive_access();
        let _error = get_error(&coolprop);
        return None;
    }
    let res: String = res.into();
    (!res.trim().is_empty()).then_some(res)
}

// Low-level setters that update CoolProp without touching `crate::config`.
// The public `CoolProp::set_debug_level` and `CoolProp::set_config` methods live in
// `crate::config` so synchronization with `CONFIG` keeps dependencies one-way
// (`config -> native`).
pub(crate) fn set_debug_level(level: u8) {
    let coolprop = COOLPROP.exclusive_access();
    unsafe {
        coolprop.set_debug_level(level.clamp(MIN_DEBUG_LEVEL, MAX_DEBUG_LEVEL).into());
    }
}

pub(crate) fn set_config(key: &str, value: &ConfigValue<'_>) -> Result<()> {
    let c_key = c_string("key", key)?;
    if matches!(value, ConfigValue::Float(val) if !val.is_finite()) {
        return Err(CoolPropError::NonFiniteConfigValue { key: key.to_owned() });
    }
    let coolprop = COOLPROP.exclusive_access();
    set_config_with(&coolprop, &c_key, value)
}

fn set_config_with(
    coolprop: &ExclusiveAccess<'_>,
    key: &CString,
    value: &ConfigValue,
) -> Result<()> {
    let _stale_error = get_error(coolprop);
    match value {
        ConfigValue::Bool(val) => unsafe {
            coolprop.set_config_bool(key.as_ptr(), *val);
        },
        ConfigValue::Float(val) => unsafe {
            coolprop.set_config_double(key.as_ptr(), *val);
        },
        ConfigValue::Char(val) => {
            let c_string = c_string("value", val.to_string())?;
            unsafe {
                coolprop.set_config_string(key.as_ptr(), c_string.as_ptr());
            }
        }
        ConfigValue::OptionPath(val) => {
            let path = val.map_or_else(String::new, |p| p.to_string_lossy().into_owned());
            let c_string = c_string("value", path)?;
            unsafe {
                coolprop.set_config_string(key.as_ptr(), c_string.as_ptr());
            }
        }
    }
    let error = get_error(coolprop);
    error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;
    use crate::{
        io::{GlobalParam::*, SubstanceParam::*},
        substance::Pure,
    };

    #[test]
    fn get_debug_level() {
        // When
        let res = CoolProp::get_debug_level();

        // Then
        assert_eq!(res, MIN_DEBUG_LEVEL);
    }

    #[test]
    fn set_debug_level() {
        // When
        CoolProp::set_debug_level(MIN_DEBUG_LEVEL);
        let res = CoolProp::get_debug_level();

        // Then
        assert_eq!(res, MIN_DEBUG_LEVEL);
    }

    #[test]
    fn set_config_with_stale_error() {
        // Given
        let coolprop = COOLPROP.exclusive_access();
        let _previous_error = get_error(&coolprop);
        let failed = unsafe {
            coolprop.PropsSI(
                c"D".as_ptr(),
                c"P".as_ptr(),
                101_325.0,
                c"T".as_ptr(),
                293.15,
                c"DefinitelyMissingFluid".as_ptr(),
            )
        };
        let key = c_string("key", "DONT_CHECK_PROPERTY_LIMITS").unwrap();
        let value = ConfigValue::Bool(false);

        // When
        let res = set_config_with(&coolprop, &key, &value);

        // Then
        assert!(!failed.is_finite());
        assert!(res.is_ok());
    }

    #[rstest]
    #[case(Version, true)]
    #[case(GitRevision, true)]
    #[case(HomePath, true)]
    #[case(PendingWarning, false)]
    #[case(PureList, true)]
    #[case(IncompPureList, true)]
    #[case(BinaryMixList, true)]
    #[case(PredefinedMixList, true)]
    #[case(CubicList, true)]
    #[case(MixBinaryPairsList, true)]
    #[case(ParamList, true)]
    #[case(CubicJsonSchema, true)]
    #[case(PcSaftJsonSchema, true)]
    #[case("version", true)]
    #[case("gitrevision", true)]
    #[case("HOME", true)]
    #[case("warnstring", false)]
    #[case("fluids_list", true)]
    #[case("incompressible_list_pure", true)]
    #[case("incompressible_list_solution", true)]
    #[case("predefined_mixtures", true)]
    #[case("cubic_fluids_list", true)]
    #[case("mixture_binary_pairs_list", true)]
    #[case("parameter_list", true)]
    #[case("cubic_fluids_schema", true)]
    #[case("pcsaft_fluids_schema", true)]
    #[case("", false)]
    #[case(" ", false)]
    #[case("Hello, World!", false)]
    fn get_global_param(#[case] param: impl AsRef<str>, #[case] is_some: bool) {
        // When
        let res = CoolProp::get_global_param(param);

        // Then
        assert_eq!(res.is_some(), is_some);
    }

    #[test]
    fn get_global_param_interior_nul() {
        // When
        let res = CoolProp::get_global_param("version\0");

        // Then
        assert!(res.is_none());
    }

    #[test]
    fn get_global_param_long_home() {
        use std::{env, process::Command};

        const ENV_CHILD_MARKER: &str = "RFLUIDS_LONG_HOME_CHILD";
        let expected = format!("/tmp/{}", "a".repeat(150));

        if env::var_os(ENV_CHILD_MARKER).is_none() {
            let exe = env::current_exe().unwrap();
            let output = Command::new(exe)
                .args([
                    "--exact",
                    "native::utils::tests::get_global_param_long_home",
                    "--nocapture",
                ])
                .env("HOME", &expected)
                .env("USERPROFILE", &expected)
                .env(ENV_CHILD_MARKER, "1")
                .output()
                .unwrap();
            assert!(output.status.success());
            return;
        }

        // When
        let res = CoolProp::get_global_param(HomePath);

        // Then
        assert_eq!(res.as_deref(), Some(expected.as_str()));
    }

    #[rstest]
    #[case(Name, true)]
    #[case(Aliases, true)]
    #[case(AliasesBar, true)]
    #[case(RefpropName, true)]
    #[case(Cas, true)]
    #[case(Inchi, true)]
    #[case(InchiKey, true)]
    #[case(ChemSpiderId, true)]
    #[case(Smiles, true)]
    #[case(Ashrae34, true)]
    #[case(TwoDPngUrl, true)]
    #[case(BibtexEos, true)]
    #[case(BibtexCp0, false)]
    #[case(BibtexConductivity, true)]
    #[case(BibtexMeltingLine, true)]
    #[case(BibtexSurfaceTension, true)]
    #[case(BibtexViscosity, true)]
    #[case(IsPure, true)]
    #[case(Formula, true)]
    #[case(Metadata, true)]
    #[case("name", true)]
    #[case("aliases", true)]
    #[case("aliases_bar", true)]
    #[case("REFPROP_name", true)]
    #[case("CAS", true)]
    #[case("InChI", true)]
    #[case("InChIKey", true)]
    #[case("CHEMSPIDER_ID", true)]
    #[case("SMILES", true)]
    #[case("ASHRAE34", true)]
    #[case("2DPNG_URL", true)]
    #[case("BibTeX-EOS", true)]
    #[case("BibTeX-CP0", false)]
    #[case("BibTeX-CONDUCTIVITY", true)]
    #[case("BibTeX-MELTING_LINE", true)]
    #[case("BibTeX-SURFACE_TENSION", true)]
    #[case("BibTeX-VISCOSITY", true)]
    #[case("pure", true)]
    #[case("formula", true)]
    #[case("JSON", true)]
    #[case("", false)]
    #[case(" ", false)]
    #[case("Hello, World!", false)]
    fn get_substance_param(#[case] param: impl AsRef<str>, #[case] is_some: bool) {
        // Given
        let substance = Pure::Water;

        // When
        let res = CoolProp::get_substance_param(substance, param);

        // Then
        assert_eq!(res.is_some(), is_some);
    }

    #[test]
    fn get_substance_param_interior_nul_composition_id() {
        // When
        let res = CoolProp::get_substance_param("Water\0", "name");

        // Then
        assert!(res.is_none());
    }

    #[test]
    fn get_substance_param_interior_nul_param() {
        // When
        let res = CoolProp::get_substance_param("Water", "name\0");

        // Then
        assert!(res.is_none());
    }
}
