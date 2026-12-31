//! `CoolProp` backends.
//!
//! This module provides types for specifying `CoolProp` backends,
//! which determine the underlying equation of state or calculation method used
//! for thermophysical property calculations.
//!
//! # Types
//!
//! The main types provided by this module are:
//!
//! - [`Backend`] -- represents a `CoolProp` backend, either base or tabular
//! - [`BaseBackend`] -- base backends (e.g., `HEOS`, `REFPROP`, `IF97`, etc.)
//! - [`TabularMethod`] -- tabular methods (e.g., `TTSE`, `BICUBIC`, `SVDSBTL`)
//!
//! # Backend Selection
//!
//! By default, [`Fluid`](crate::fluid::Fluid) uses the default backend for each substance.
//! You can override this using [`Fluid::builder`](crate::fluid::Fluid::builder)
//! to specify a custom backend name.
//!
//! For example, to use the `IF97` backend for water:
//!
//! ```
//! use rfluids::prelude::*;
//!
//! let water = Fluid::builder().substance(Pure::Water).backend(BaseBackend::If97).build()?;
//!
//! assert_eq!(water.backend().name(), "IF97");
//! # Ok::<(), rfluids::Error>(())
//! ```

mod base;
mod default;
mod tabular;

use std::{
    borrow::Cow,
    fmt::{Display, Formatter},
    str::FromStr,
};

pub use base::*;
pub use default::*;
pub use tabular::*;

use crate::ParseError;

/// `CoolProp` backend.
///
/// This enum represents a `CoolProp` backend, which can be either a base backend
/// or a tabular backend that combines a tabular method with a base backend.
///
/// # Examples
///
/// Creating a base backend:
///
/// ```
/// use rfluids::prelude::*;
///
/// let base = Backend::Base(BaseBackend::Heos);
/// // or
/// let base: Backend = BaseBackend::Heos.into();
/// assert_eq!(base.name(), "HEOS");
/// ```
///
/// Creating a tabular backend:
///
/// ```
/// use rfluids::prelude::*;
///
/// let tabular = Backend::Tabular { base: BaseBackend::Heos, method: TabularMethod::Ttse };
/// // or
/// let tabular = BaseBackend::Heos.with(TabularMethod::Ttse);
/// assert_eq!(tabular.name(), "TTSE&HEOS");
///
/// let svd = BaseBackend::Heos.with(TabularMethod::SvdSbtl);
/// assert_eq!(svd.name(), "SVDSBTL&HEOS");
/// ```
///
/// Conversion between [`&str`](str):
///
/// ```
/// use std::str::FromStr;
///
/// use rfluids::prelude::*;
///
/// assert_eq!(Backend::from_str("HEOS"), Ok(BaseBackend::Heos.into()));
/// assert_eq!(Backend::try_from("ttse&heos"), Ok(BaseBackend::Heos.with(TabularMethod::Ttse)));
/// ```
///
/// # [`serde`](https://crates.io/crates/serde) Support
///
/// Enable the `serde` feature to serialize and deserialize `Backend`.
///
/// Serializes as a `CoolProp` backend name string (e.g., `"HEOS"` or `"TTSE&HEOS"`) and parses
/// case-insensitively via [`FromStr`] during deserialization.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Backend {
    /// Base backend.
    Base(BaseBackend),
    /// Tabular backend.
    Tabular {
        /// The base backend to use for generating the tables.
        base: BaseBackend,
        /// The tabular interpolation method.
        method: TabularMethod,
    },
}

impl Backend {
    /// Returns the backend name as recognized by `CoolProp`.
    ///
    /// For base backends, returns the backend name directly.
    /// For tabular backends, returns the formatted name in the form
    /// `"METHOD&BASE"` (e.g., `"TTSE&HEOS"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let base: Backend = BaseBackend::If97.into();
    /// assert_eq!(base.name(), "IF97");
    ///
    /// let tabular = BaseBackend::Refprop.with(TabularMethod::Bicubic);
    /// assert_eq!(tabular.name(), "BICUBIC&REFPROP");
    /// ```
    #[must_use]
    pub fn name(&self) -> Cow<'static, str> {
        match self {
            Backend::Base(base) => Cow::Borrowed(base.into()),
            Backend::Tabular { method, base } => Cow::Owned(format!("{method}&{base}")),
        }
    }
}

impl Display for Backend {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl From<BaseBackend> for Backend {
    fn from(value: BaseBackend) -> Self {
        Self::Base(value)
    }
}

impl FromStr for Backend {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((method, base)) = s.split_once('&') {
            let method = TabularMethod::from_str(method).map_err(|_| ParseError::new::<Self>(s))?;
            let base = BaseBackend::from_str(base).map_err(|_| ParseError::new::<Self>(s))?;
            Ok(Self::Tabular { base, method })
        } else {
            BaseBackend::from_str(s).map(Self::Base).map_err(|_| ParseError::new::<Self>(s))
        }
    }
}

impl TryFrom<&str> for Backend {
    type Error = ParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::from_str(value)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Backend {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.name())
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Backend {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        crate::serde::deserialize_from_str(deserializer)
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::{BaseBackend::*, TabularMethod::*, *};

    #[rstest]
    #[case(Heos, "HEOS", false)]
    #[case(Refprop, "REFPROP", false)]
    #[case(Incomp, "INCOMP", false)]
    #[case(If97, "IF97", false)]
    #[case(Srk, "SRK", false)]
    #[case(Pr, "PR", false)]
    #[case(VtPr, "VTPR", false)]
    #[case(PcSaft, "PCSAFT", false)]
    #[case(Heos.with(Ttse), "TTSE&HEOS", true)]
    #[case(Refprop.with(Ttse), "TTSE&REFPROP", true)]
    #[case(Incomp.with(Ttse), "TTSE&INCOMP", true)]
    #[case(If97.with(Ttse), "TTSE&IF97", true)]
    #[case(Srk.with(Ttse), "TTSE&SRK", true)]
    #[case(Pr.with(Ttse), "TTSE&PR", true)]
    #[case(VtPr.with(Ttse), "TTSE&VTPR", true)]
    #[case(PcSaft.with(Ttse), "TTSE&PCSAFT", true)]
    #[case(Heos.with(Bicubic), "BICUBIC&HEOS", true)]
    #[case(Refprop.with(Bicubic), "BICUBIC&REFPROP", true)]
    #[case(Incomp.with(Bicubic), "BICUBIC&INCOMP", true)]
    #[case(If97.with(Bicubic), "BICUBIC&IF97", true)]
    #[case(Srk.with(Bicubic), "BICUBIC&SRK", true)]
    #[case(Pr.with(Bicubic), "BICUBIC&PR", true)]
    #[case(VtPr.with(Bicubic), "BICUBIC&VTPR", true)]
    #[case(PcSaft.with(Bicubic), "BICUBIC&PCSAFT", true)]
    #[case(Heos.with(SvdSbtl), "SVDSBTL&HEOS", true)]
    #[case(If97.with(SvdSbtl), "SVDSBTL&IF97", true)]
    #[case(Refprop.with(SvdSbtl), "SVDSBTL&REFPROP", true)]
    fn name(#[case] sut: impl Into<Backend>, #[case] expected: &str, #[case] is_owned: bool) {
        // Given
        let sut = sut.into();

        // When
        let res = sut.name();

        // Then
        assert_eq!(res, expected);
        assert_eq!(matches!(res, Cow::Owned(_)), is_owned);
    }

    #[rstest]
    #[case(Heos, "HEOS")]
    #[case(If97, "IF97")]
    #[case(Heos.with(Ttse), "TTSE&HEOS")]
    #[case(Refprop.with(Bicubic), "BICUBIC&REFPROP")]
    #[case(Heos.with(SvdSbtl), "SVDSBTL&HEOS")]
    fn display(#[case] sut: impl Into<Backend>, #[case] expected: &str) {
        // Given
        let sut = sut.into();

        // When
        let res = sut.to_string();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(vec!["HEOS", "heos"], Heos)]
    #[case(vec!["IF97", "if97"], If97)]
    #[case(vec!["TTSE&HEOS", "ttse&heos"], Heos.with(Ttse))]
    #[case(vec!["BICUBIC&REFPROP", "bicubic&refprop"], Refprop.with(Bicubic))]
    #[case(vec!["SVDSBTL&HEOS", "svdsbtl&heos"], Heos.with(SvdSbtl))]
    fn from_valid_str(#[case] valid: Vec<&str>, #[case] expected: impl Into<Backend>) {
        // Given
        let expected = expected.into();

        for s in valid {
            // When
            let res1 = Backend::from_str(s).unwrap();
            let res2 = Backend::try_from(s).unwrap();

            // Then
            assert_eq!(res1, expected);
            assert_eq!(res2, expected);
        }
    }

    #[rstest]
    #[case("")]
    #[case("UNKNOWN")]
    #[case("TTSE")]
    #[case("TTSE&")]
    #[case("&HEOS")]
    #[case("TTSE&UNKNOWN")]
    #[case("UNKNOWN&HEOS")]
    #[case("TTSE&HEOS&EXTRA")]
    fn from_invalid_str(#[case] invalid: &str) {
        // When
        let err1 = Backend::from_str(invalid).unwrap_err();
        let err2 = Backend::try_from(invalid).unwrap_err();

        // Then
        assert_eq!(err1, err2);
        assert_eq!(err1.target(), "Backend");
        assert_eq!(err1.value(), invalid);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(Heos, r#""HEOS""#)]
    #[case(If97, r#""IF97""#)]
    #[case(Heos.with(Ttse), r#""TTSE&HEOS""#)]
    #[case(Refprop.with(Bicubic), r#""BICUBIC&REFPROP""#)]
    #[case(Heos.with(SvdSbtl), r#""SVDSBTL&HEOS""#)]
    fn serde(#[case] sut: impl Into<Backend>, #[case] expected: &str) {
        // Given
        let sut = sut.into();

        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: Backend = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""heos""#, Heos)]
    #[case(r#""ttse&heos""#, Heos.with(Ttse))]
    fn serde_case_insensitive(#[case] json: &str, #[case] expected: impl Into<Backend>) {
        // When
        let res: Backend = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected.into());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""""#)]
    #[case(r#""TTSE&UNKNOWN""#)]
    #[case(r#""UNKNOWN&HEOS""#)]
    fn serde_invalid_str(#[case] json: &str) {
        // When
        let res: Result<Backend, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_type() {
        // When
        let res: Result<Backend, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }
}
