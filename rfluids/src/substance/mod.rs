//! `CoolProp` substances.
//!
//! Provides types and functionality for working with `CoolProp` substances.
//!
//! This module defines various substance types that can be used with `CoolProp`,
//! including pure substances and different types of mixtures.
//!
//! # Types
//!
//! The main types provided by this module are:
//!
//! - [`Substance`] -- an enum representing different types of substances:
//!
//!     - [`Pure`] -- pure or pseudo-pure substances
//!     - [`IncompPure`] -- incompressible pure substances
//!     - [`PredefinedMix`] -- predefined mixtures
//!     - [`BinaryMix`] -- binary mixtures with specified fraction _(mass-based or volume-based)_:
//!
//!         - [`BinaryMixKind`] -- binary mixture kinds
//!
//!     - [`CustomMix`] -- custom mixtures:
//!
//!         - [`CustomMixKind`] -- custom mixture kinds
//!
//! Each substance type can be converted into the [`Substance`] enum
//! using the standard [`From`]/[`Into`] traits.

mod binary_mix;
mod custom_mix;
mod incomp_pure;
mod predefined_mix;
mod pure;
mod with_backend;

use std::{
    borrow::Cow,
    fmt::{Display, Formatter},
};

pub use binary_mix::*;
pub use custom_mix::*;
pub use incomp_pure::*;
pub use predefined_mix::*;
pub use pure::*;
pub use with_backend::*;

use crate::fluid::backend::{Backend, DefaultBackend};

/// `CoolProp` substance.
///
/// This enum represents different types of substances that can be used in `CoolProp`.
/// Each variant corresponds to a specific type of substance:
///
/// - [`Pure`] -- represents a pure or pseudo-pure substance
/// - [`IncompPure`] -- represents an incompressible pure substance
/// - [`PredefinedMix`] -- represents a predefined mixture
/// - [`BinaryMix`] -- represents an incompressible binary mixture _(mass-based or volume-based)_
/// - [`CustomMix`] -- represents a custom mixture
///
/// `Substance` enum provides [`From`] implementations for each of its variants,
/// allowing for easy conversion from specific substance types to the `Substance` enum.
///
/// # [`serde`](https://crates.io/crates/serde) Support
///
/// Enable the `serde` feature to serialize and deserialize `Substance`.
///
/// In self-describing formats (such as JSON, TOML, or YAML), `Substance` uses an externally
/// tagged `snake_case` enum representation:
///
/// ```json
/// {"pure": "Water"}
/// {"incomp_pure": "Water"}
/// {"predefined_mix": "R444A.mix"}
/// {"binary_mix": {"kind": "MPG", "fraction": 0.4}}
/// {"custom_mix": {"kind": "mass_based", "components": {"Water": 0.6, "Ethanol": 0.4}}}
/// ```
///
/// Binary (non-self-describing) formats are also supported using variant indices `0..=4`.
#[derive(Clone, Debug, PartialEq)]
pub enum Substance {
    /// Pure or pseudo-pure substance.
    Pure(Pure),
    /// Incompressible pure substance.
    IncompPure(IncompPure),
    /// Predefined mixture.
    PredefinedMix(PredefinedMix),
    /// Incompressible binary mixture _(mass-based or volume-based)_.
    BinaryMix(BinaryMix),
    /// Custom mixture.
    CustomMix(CustomMix),
}

impl Substance {
    /// Creates a new [`SubstanceWithBackend`] by cloning this substance and pairing it
    /// with the specified backend.
    ///
    /// This method borrows `self`, so the original substance remains available for use.
    /// If you don't need the original substance after this operation, consider using
    /// [`into_with_backend`](Self::into_with_backend) to avoid the clone.
    ///
    /// # See Also
    ///
    /// - [`Backend`]
    /// - [`SubstanceWithBackend`]
    /// - [`into_with_backend`](Self::into_with_backend)
    /// - [`with_default_backend`](Self::with_default_backend)
    /// - [`into_with_default_backend`](Self::into_with_default_backend)
    #[must_use]
    pub fn with_backend(&self, backend: impl Into<Backend>) -> SubstanceWithBackend {
        SubstanceWithBackend { substance: self.clone(), backend: backend.into() }
    }

    /// Creates a new [`SubstanceWithBackend`] by consuming this substance and pairing it
    /// with the specified backend.
    ///
    /// This method takes ownership of `self`, avoiding the need to clone the substance.
    /// If you need to keep the original substance, use
    /// [`with_backend`](Self::with_backend) instead.
    ///
    /// # See Also
    ///
    /// - [`Backend`]
    /// - [`SubstanceWithBackend`]
    /// - [`with_backend`](Self::with_backend)
    /// - [`with_default_backend`](Self::with_default_backend)
    /// - [`into_with_default_backend`](Self::into_with_default_backend)
    #[must_use]
    pub fn into_with_backend(self, backend: impl Into<Backend>) -> SubstanceWithBackend {
        SubstanceWithBackend { substance: self, backend: backend.into() }
    }

    /// Creates a new [`SubstanceWithBackend`] by cloning this substance and pairing it
    /// with its default backend.
    ///
    /// This method borrows `self`, so the original substance remains available for use.
    /// If you don't need the original substance after this operation, consider using
    /// [`into_with_default_backend`](Self::into_with_default_backend) to avoid the clone.
    ///
    /// # See Also
    ///
    /// - [`Backend`]
    /// - [`DefaultBackend`]
    /// - [`SubstanceWithBackend`]
    /// - [`with_backend`](Self::with_backend)
    /// - [`into_with_backend`](Self::into_with_backend)
    /// - [`into_with_default_backend`](Self::into_with_default_backend)
    #[must_use]
    pub fn with_default_backend(&self) -> SubstanceWithBackend {
        self.with_backend(self.default_backend())
    }

    /// Creates a new [`SubstanceWithBackend`] by consuming this substance and pairing it
    /// with its default backend.
    ///
    /// This method takes ownership of `self`, avoiding the need to clone the substance.
    /// If you need to keep the original substance, use
    /// [`with_default_backend`](Self::with_default_backend) instead.
    ///
    /// # See Also
    ///
    /// - [`Backend`]
    /// - [`DefaultBackend`]
    /// - [`SubstanceWithBackend`]
    /// - [`with_backend`](Self::with_backend)
    /// - [`into_with_backend`](Self::into_with_backend)
    /// - [`with_default_backend`](Self::with_default_backend)
    #[must_use]
    pub fn into_with_default_backend(self) -> SubstanceWithBackend {
        let default_backend = self.default_backend();
        self.into_with_backend(default_backend)
    }

    /// Name.
    ///
    /// # Notes
    ///
    /// - This name is only partially compatible with the `CoolProp` high-level API
    ///   ([`CoolProp`](crate::native::CoolProp)): it does not include the backend prefix, which is
    ///   required for [`IncompPure`] and [`BinaryMix`]. For API-compatible names, use
    ///   [`SubstanceWithBackend::name`](crate::substance::SubstanceWithBackend::name) instead.
    /// - The name for [`CustomMix`] is constructed based on mole fractions _(i.e., mass fractions
    ///   are converted to mole-based internally)_. Components in [`CustomMix`] are sorted first by
    ///   fraction in descending order, then by name in alphabetical order (for predictable results,
    ///   since the [`HashMap`](std::collections::HashMap) used to store [`CustomMix`] components
    ///   does not guarantee ordering).
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water: Substance = Pure::Water.into();
    /// assert_eq!(water.name(), "Water");
    ///
    /// let incomp_water: Substance = IncompPure::Water.into();
    /// assert_eq!(incomp_water.name(), "Water");
    ///
    /// let r444a: Substance = PredefinedMix::R444A.into();
    /// assert_eq!(r444a.name(), "R444A.mix");
    ///
    /// let propylene_glycol: Substance = BinaryMixKind::MPG.with_fraction(0.4)?.into();
    /// assert_eq!(propylene_glycol.name(), "MPG[0.4]");
    ///
    /// let custom_mix: Substance =
    ///     CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)])?.into();
    ///
    /// // Mass fractions are converted to mole-based internally.
    /// // Components are sorted first by fraction in descending order,
    /// // then by name in alphabetical order
    /// assert_eq!(custom_mix.name(), "Water[0.8]&Ethanol[0.2]");
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub fn name(&self) -> Cow<'static, str> {
        match self {
            Substance::Pure(pure) => Cow::Borrowed(pure.into()),
            Substance::IncompPure(incomp_pure) => Cow::Borrowed(incomp_pure.into()),
            Substance::PredefinedMix(predefined_mix) => Cow::Borrowed(predefined_mix.into()),
            Substance::BinaryMix(binary_mix) => Cow::Owned(binary_mix.to_string()),
            Substance::CustomMix(custom_mix) => Cow::Owned(custom_mix.to_string()),
        }
    }

    /// Names of the substance components separated by the `&` symbol
    /// or just a single substance name.
    ///
    /// # Notes
    ///
    /// - This string is compatible with the `CoolProp` low-level API
    ///   ([`AbstractState::new`](crate::native::AbstractState::new))
    /// - For [`Pure`], [`IncompPure`], and [`PredefinedMix`], this string is identical to
    ///   [`name`](Self::name). For [`BinaryMix`] and [`CustomMix`], it differs by omitting the
    ///   fractions (e.g., `"Water&Ethanol"` instead of `"Water[0.8]&Ethanol[0.2]"`).
    /// - Components in [`CustomMix`] are sorted first by mole-fraction in descending order, then by
    ///   name in alphabetical order (for predictable results, since the
    ///   [`HashMap`](std::collections::HashMap) used to store [`CustomMix`] components does not
    ///   guarantee ordering).
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let water: Substance = Pure::Water.into();
    /// assert_eq!(water.composition_id(), "Water");
    ///
    /// let incomp_water: Substance = IncompPure::Water.into();
    /// assert_eq!(incomp_water.composition_id(), "Water");
    ///
    /// let r444a: Substance = PredefinedMix::R444A.into();
    /// assert_eq!(r444a.composition_id(), "R444A.mix");
    ///
    /// let propylene_glycol: Substance = BinaryMixKind::MPG.with_fraction(0.4)?.into();
    /// assert_eq!(propylene_glycol.composition_id(), "MPG");
    ///
    /// let custom_mix: Substance =
    ///     CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)])?.into();
    ///
    /// // Components are sorted first by mole-fraction in descending order,
    /// // then by name in alphabetical order
    /// assert_eq!(custom_mix.composition_id(), "Water&Ethanol");
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub fn composition_id(&self) -> Cow<'static, str> {
        match self {
            Substance::BinaryMix(binary_mix) => Cow::Borrowed(binary_mix.kind().into()),
            Substance::CustomMix(custom_mix) => {
                let name = custom_mix
                    .sorted_mole_components()
                    .into_iter()
                    .map(|(pure, _)| <&str>::from(pure))
                    .collect::<Vec<_>>()
                    .join("&");
                Cow::Owned(name)
            }
            _ => self.name(),
        }
    }

    /// Returns `true` if the substance is pure or pseudo-pure.
    #[must_use]
    pub const fn is_pure(&self) -> bool {
        matches!(self, Substance::Pure(_) | Substance::IncompPure(_))
    }

    /// Aliases.
    ///
    /// Returns an empty vector if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn aliases(&self) -> Vec<String> {
        match self {
            Self::Pure(pure) => pure.aliases(),
            _ => Vec::new(),
        }
    }

    /// Name used in `REFPROP`.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn refprop_name(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.refprop_name(),
            _ => None,
        }
    }

    /// Chemical Abstracts Service (CAS) registry number.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn cas(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.cas(),
            _ => None,
        }
    }

    /// International Chemical Identifier (InChI).
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn inchi(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.inchi(),
            _ => None,
        }
    }

    /// Hashed version of the International Chemical Identifier (InChIKey).
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn inchi_key(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.inchi_key(),
            _ => None,
        }
    }

    /// [`ChemSpider`](https://www.chemspider.com/) identifier.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn chemspider_id(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.chemspider_id(),
            _ => None,
        }
    }

    /// Simplified Molecular Input Line Entry System (SMILES) string.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn smiles(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.smiles(),
            _ => None,
        }
    }

    /// ASHRAE Standard 34 safety rating.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn ashrae34(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.ashrae34(),
            _ => None,
        }
    }

    /// URL to a `2D` molecular structure image.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn two_d_png_url(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.two_d_png_url(),
            _ => None,
        }
    }

    /// Equation of state BibTeX key.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn bibtex_eos(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.bibtex_eos(),
            _ => None,
        }
    }

    /// Ideal gas specific heat equation BibTeX key.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn bibtex_ideal_gas_specific_heat(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.bibtex_ideal_gas_specific_heat(),
            _ => None,
        }
    }

    /// Thermal conductivity equation BibTeX key.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn bibtex_conductivity(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.bibtex_conductivity(),
            _ => None,
        }
    }

    /// Melting line equation BibTeX key.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn bibtex_melting_line(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.bibtex_melting_line(),
            _ => None,
        }
    }

    /// Surface tension equation BibTeX key.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn bibtex_surface_tension(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.bibtex_surface_tension(),
            _ => None,
        }
    }

    /// Viscosity equation BibTeX key.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn bibtex_viscosity(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.bibtex_viscosity(),
            _ => None,
        }
    }

    /// Chemical formula in LaTeX form.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn formula(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.formula(),
            _ => None,
        }
    }

    /// JSON representation of metadata as stored in `CoolProp`.
    ///
    /// Returns [`None`] if not available or for non-[`Pure`] substances.
    #[must_use]
    pub fn metadata(&self) -> Option<String> {
        match self {
            Self::Pure(pure) => pure.metadata(),
            _ => None,
        }
    }
}

impl Display for Substance {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name())
    }
}

impl From<Pure> for Substance {
    fn from(value: Pure) -> Self {
        Self::Pure(value)
    }
}

impl From<IncompPure> for Substance {
    fn from(value: IncompPure) -> Self {
        Self::IncompPure(value)
    }
}

impl From<PredefinedMix> for Substance {
    fn from(value: PredefinedMix) -> Self {
        Self::PredefinedMix(value)
    }
}

impl From<BinaryMix> for Substance {
    fn from(value: BinaryMix) -> Self {
        Self::BinaryMix(value)
    }
}

impl From<CustomMix> for Substance {
    fn from(value: CustomMix) -> Self {
        Self::CustomMix(value)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Substance {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Pure(pure) => serializer.serialize_newtype_variant("Substance", 0, "pure", pure),
            Self::IncompPure(incomp_pure) => {
                serializer.serialize_newtype_variant("Substance", 1, "incomp_pure", incomp_pure)
            }
            Self::PredefinedMix(predefined_mix) => serializer.serialize_newtype_variant(
                "Substance",
                2,
                "predefined_mix",
                predefined_mix,
            ),
            Self::BinaryMix(binary_mix) => {
                serializer.serialize_newtype_variant("Substance", 3, "binary_mix", binary_mix)
            }
            Self::CustomMix(custom_mix) => {
                serializer.serialize_newtype_variant("Substance", 4, "custom_mix", custom_mix)
            }
        }
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Substance {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, EnumAccess, VariantAccess, Visitor};

        const VARIANTS: &[&str] =
            &["pure", "incomp_pure", "predefined_mix", "binary_mix", "custom_mix"];

        enum Variant {
            Pure,
            IncompPure,
            PredefinedMix,
            BinaryMix,
            CustomMix,
        }

        impl<'de> serde::Deserialize<'de> for Variant {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct VariantVisitor;

                impl Visitor<'_> for VariantVisitor {
                    type Value = Variant;

                    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                        formatter.write_str("variant identifier")
                    }

                    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
                    where
                        E: de::Error,
                    {
                        match value {
                            0 => Ok(Variant::Pure),
                            1 => Ok(Variant::IncompPure),
                            2 => Ok(Variant::PredefinedMix),
                            3 => Ok(Variant::BinaryMix),
                            4 => Ok(Variant::CustomMix),
                            _ => Err(de::Error::invalid_value(
                                de::Unexpected::Unsigned(value),
                                &"variant index 0 <= i < 5",
                            )),
                        }
                    }

                    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
                    where
                        E: de::Error,
                    {
                        match value {
                            "pure" => Ok(Variant::Pure),
                            "incomp_pure" => Ok(Variant::IncompPure),
                            "predefined_mix" => Ok(Variant::PredefinedMix),
                            "binary_mix" => Ok(Variant::BinaryMix),
                            "custom_mix" => Ok(Variant::CustomMix),
                            _ => Err(de::Error::unknown_variant(value, VARIANTS)),
                        }
                    }
                }

                deserializer.deserialize_identifier(VariantVisitor)
            }
        }

        struct SubstanceVisitor;

        impl<'de> Visitor<'de> for SubstanceVisitor {
            type Value = Substance;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("enum Substance")
            }

            fn visit_enum<A>(self, data: A) -> Result<Self::Value, A::Error>
            where
                A: EnumAccess<'de>,
            {
                let (variant, access) = data.variant()?;
                match variant {
                    Variant::Pure => Ok(Substance::Pure(access.newtype_variant()?)),
                    Variant::IncompPure => Ok(Substance::IncompPure(access.newtype_variant()?)),
                    Variant::PredefinedMix => {
                        Ok(Substance::PredefinedMix(access.newtype_variant()?))
                    }
                    Variant::BinaryMix => Ok(Substance::BinaryMix(access.newtype_variant()?)),
                    Variant::CustomMix => Ok(Substance::CustomMix(access.newtype_variant()?)),
                }
            }
        }

        deserializer.deserialize_enum("Substance", VARIANTS, SubstanceVisitor)
    }
}

#[cfg(test)]
mod tests {
    use rstest::*;

    use super::*;
    use crate::fluid::backend::BaseBackend;

    #[test]
    fn with_backend() {
        // Given
        let sut: Substance = Pure::Water.into();

        // When
        let res = sut.with_backend(BaseBackend::If97);

        // Then
        assert_eq!(res, SubstanceWithBackend { substance: sut, backend: BaseBackend::If97.into() });
    }

    #[test]
    fn with_default_backend() {
        // Given
        let sut: Substance = Pure::Water.into();

        // When
        let res = sut.with_default_backend();

        // Then
        assert_eq!(res, SubstanceWithBackend { substance: sut, backend: BaseBackend::Heos.into() });
    }

    #[test]
    fn into_with_backend() {
        // Given
        let sut: Substance = Pure::Water.into();

        // When
        let res = sut.into_with_backend(BaseBackend::If97);

        // Then
        assert_eq!(
            res,
            SubstanceWithBackend {
                substance: Pure::Water.into(),
                backend: BaseBackend::If97.into()
            }
        );
    }

    #[test]
    fn into_with_default_backend() {
        // Given
        let sut: Substance = Pure::Water.into();

        // When
        let res = sut.into_with_default_backend();

        // Then
        assert_eq!(
            res,
            SubstanceWithBackend {
                substance: Pure::Water.into(),
                backend: BaseBackend::Heos.into()
            }
        );
    }

    #[rstest]
    #[case(Pure::Water, "Water")]
    #[case(IncompPure::Water, "Water")]
    #[case(PredefinedMix::R444A, "R444A.mix")]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), "MPG[0.4]")]
    #[case(
        CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(),
        "Water[0.8]&Ethanol[0.2]"
    )]
    #[case(
        CustomMix::mole_based(
            [(Pure::Methanol, 0.1), (Pure::Ethanol, 0.1), (Pure::Water, 0.8)]
        ).unwrap(),
        "Water[0.8]&Ethanol[0.1]&Methanol[0.1]"
    )]
    fn name(#[case] sut: impl Into<Substance>, #[case] expected: &str) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.name();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(Pure::Water, "Water")]
    #[case(IncompPure::Water, "Water")]
    #[case(PredefinedMix::R444A, "R444A.mix")]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), "MPG[0.4]")]
    #[case(
        CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(),
        "Water[0.8]&Ethanol[0.2]"
    )]
    fn display(#[case] sut: impl Into<Substance>, #[case] expected: &str) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.to_string();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(Pure::Water, "Water")]
    #[case(IncompPure::Water, "Water")]
    #[case(PredefinedMix::R444A, "R444A.mix")]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), "MPG")]
    #[case(
        CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(),
        "Water&Ethanol"
    )]
    #[case(
        CustomMix::mole_based(
            [(Pure::Methanol, 0.1), (Pure::Ethanol, 0.1), (Pure::Water, 0.8)]
        ).unwrap(),
        "Water&Ethanol&Methanol"
    )]
    fn composition_id(#[case] sut: impl Into<Substance>, #[case] expected: &str) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.composition_id();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(Pure::Water, true)]
    #[case(IncompPure::Water, true)]
    #[case(PredefinedMix::R444A, false)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), false)]
    #[case(
        CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(),
        false
    )]
    #[case(
        CustomMix::mole_based(
            [(Pure::Methanol, 0.1), (Pure::Ethanol, 0.1), (Pure::Water, 0.8)]
        ).unwrap(),
        false
    )]
    fn is_pure(#[case] sut: impl Into<Substance>, #[case] expected: bool) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.is_pure();

        // Then
        assert_eq!(res, expected);
    }

    #[test]
    fn is_pure_const() {
        // Given
        const PURE: Substance = Substance::Pure(Pure::Water);
        const INCOMP_PURE: Substance = Substance::IncompPure(IncompPure::Water);
        const PREDEFINED_MIX: Substance = Substance::PredefinedMix(PredefinedMix::R444A);

        // When
        const RES: [bool; 3] = [PURE.is_pure(), INCOMP_PURE.is_pure(), PREDEFINED_MIX.is_pure()];

        // Then
        assert_eq!(RES, [true, true, false]);
    }

    #[rstest]
    #[case(Pure::Water, vec!["water", "WATER", "H2O", "h2o", "R718"])]
    #[case(Pure::PropyleneGlycol, vec!["1,2-Propanediol", "PROPYLENEGLYCOL", "PGLYCOL", "PG"])] // cspell: disable-line
    #[case(IncompPure::Water, Vec::new())]
    #[case(PredefinedMix::R444A, Vec::new())]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), Vec::new())]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), Vec::new())]
    fn aliases(#[case] sut: impl Into<Substance>, #[case] expected: Vec<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.aliases();

        // Then
        assert_eq!(res, expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("WATER"))]
    #[case(IncompPure::Water, None)]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn refprop_name(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.refprop_name();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("7732-18-5"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("75-10-5"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn cas(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.cas();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("InChI=1S/H2O/h1H2"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("InChI=1S/CH2F2/c2-1-3/h1H2"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn inchi(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.inchi();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("XLYOFNOQVPJJNP-UHFFFAOYSA-N"))] // cspell: disable-line
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("RWRIWBAIICGTTQ-UHFFFAOYSA-N"))] // cspell: disable-line
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn inchi_key(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.inchi_key();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("937"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("6105"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn chemspider_id(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.chemspider_id();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("O"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("C(F)F"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn smiles(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.smiles();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("A1"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("A2"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn ashrae34(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.ashrae34();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("http://www.chemspider.com/ImagesHandler.ashx?id=937"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("http://www.chemspider.com/ImagesHandler.ashx?id=6105"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn two_d_png_url(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.two_d_png_url();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("Wagner-JPCRD-2002"))] // cspell: disable-line
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("TillnerRoth-JPCRD-1997"))] // cspell: disable-line
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn bibtex_eos(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.bibtex_eos();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::R13, Some("Platzer-BOOK-1990"))] // cspell: disable-line
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, None)]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::R22, 0.2), (Pure::R13, 0.8)]).unwrap(), None)]
    fn bibtex_ideal_gas_specific_heat(
        #[case] sut: impl Into<Substance>,
        #[case] expected: Option<&str>,
    ) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.bibtex_ideal_gas_specific_heat();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("Huber-JPCRD-2012"))] // cspell: disable-line
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("Huber-IECR-2003"))] // cspell: disable-line
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn bibtex_conductivity(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.bibtex_conductivity();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("IAPWS-Melting-2011"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, None)]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn bibtex_melting_line(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.bibtex_melting_line();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("Mulero-JPCRD-2012"))] // cspell: disable-line
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("Mulero-JPCRD-2012"))] // cspell: disable-line
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn bibtex_surface_tension(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.bibtex_surface_tension();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("Huber-JPCRD-2009"))] // cspell: disable-line
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("Bell-PURDUE-2016-ETA"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn bibtex_viscosity(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.bibtex_viscosity();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, Some("H_{2}O_{1}"))]
    #[case(IncompPure::Water, None)]
    #[case(Pure::R32, Some("C_{1}F_{2}H_{2}"))]
    #[case(PredefinedMix::R444A, None)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), None)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), None)]
    fn formula(#[case] sut: impl Into<Substance>, #[case] expected: Option<&str>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.formula();

        // Then
        assert_eq!(res.as_deref(), expected);
    }

    #[rstest]
    #[case(Pure::Water, true)]
    #[case(IncompPure::Water, false)]
    #[case(Pure::R32, true)]
    #[case(PredefinedMix::R444A, false)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap(), false)]
    #[case(CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(), false)]
    fn metadata(#[case] sut: impl Into<Substance>, #[case] is_some: bool) {
        // Given
        let sut: Substance = sut.into();

        // When
        let res = sut.metadata();

        // Then
        assert_eq!(res.is_some(), is_some);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(Pure::Water, r#"{"pure":"Water"}"#)]
    #[case(IncompPure::Water, r#"{"incomp_pure":"Water"}"#)]
    #[case(PredefinedMix::R444A, r#"{"predefined_mix":"R444A.mix"}"#)]
    #[case(
        BinaryMixKind::MPG.with_fraction(0.4).unwrap(),
        r#"{"binary_mix":{"kind":"MPG","fraction":0.4}}"#
    )]
    #[case(
        CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap(),
        r#"{"custom_mix":{"kind":"mass_based","components":{"Water":0.6,"Ethanol":0.4}}}"#
    )]
    fn serde(#[case] sut: impl Into<Substance>, #[case] expected: &str) {
        // Given
        let sut: Substance = sut.into();

        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: Substance = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("{}")]
    #[case("{1:2}")]
    #[case(r#"{"unknown":"Water"}"#)]
    #[case(r#"{"pure":"Unknown"}"#)]
    #[case(r#"{"incomp_pure":"Unknown"}"#)]
    #[case(r#"{"predefined_mix":"Unknown"}"#)]
    #[case(r#"{"binary_mix":42}"#)]
    #[case(r#"{"custom_mix":42}"#)]
    #[case(r#"{"pure":"Water","incomp_pure":"Water"}"#)]
    #[case(r#"{"pure":"Water",1:2}"#)]
    #[case("42")]
    fn serde_invalid(#[case] json: &str) {
        // When
        let res: Result<Substance, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(Pure::Water)]
    #[case(IncompPure::Water)]
    #[case(PredefinedMix::R444A)]
    #[case(BinaryMixKind::MPG.with_fraction(0.4).unwrap())]
    #[case(CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap())]
    fn serde_binary(#[case] sut: impl Into<Substance>) {
        // Given
        let sut: Substance = sut.into();

        // When
        let bytes = postcard::to_allocvec(&sut).unwrap();
        let deserialized: Substance = postcard::from_bytes(&bytes).unwrap();

        // Then
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(&[])]
    #[case(&[0])]
    #[case(&[5])]
    fn serde_binary_invalid(#[case] bytes: &[u8]) {
        // When
        let res: Result<Substance, _> = postcard::from_bytes(bytes);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_type() {
        use ::serde::de::{Deserialize, value};

        // Given
        let deserializer = value::U64Deserializer::<value::Error>::new(42);

        // When
        let res = Substance::deserialize(deserializer);

        // Then
        assert!(res.unwrap_err().to_string().contains("enum Substance"));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_variant_type() {
        use ::serde::de::{Deserialize, value};

        // Given
        let map = value::MapDeserializer::<_, value::Error>::new([(true, "Water")].into_iter());
        let deserializer = value::MapAccessDeserializer::new(map);

        // When
        let res = Substance::deserialize(deserializer);

        // Then
        assert!(res.unwrap_err().to_string().contains("variant identifier"));
    }
}
