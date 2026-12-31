// cSpell:disable

use std::{
    fmt::{Display, Formatter},
    str::FromStr,
};

use strum::EnumProperty;

/// `CoolProp` incompressible binary mixtures _(mass-based or volume-based)_.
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
/// assert_eq!(BinaryMixKind::MPG.as_ref(), "MPG");
/// assert_eq!(BinaryMixKind::MPG.to_string(), "MPG");
/// assert_eq!(BinaryMixKind::from_str("MPG"), Ok(BinaryMixKind::MPG));
/// assert_eq!(BinaryMixKind::try_from("MPG"), Ok(BinaryMixKind::MPG));
/// ```
///
/// # See Also
///
/// - [Incompressible Substances](https://coolprop.org/fluid_properties/Incompressibles.html)
#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    PartialEq,
    strum_macros::AsRefStr,
    strum_macros::Display,
    strum_macros::EnumProperty,
    strum_macros::EnumString,
    strum_macros::IntoStaticStr,
)]
#[strum(
    ascii_case_insensitive,
    parse_err_ty = crate::ParseError,
    parse_err_fn = crate::ParseError::new::<Self>
)]
#[cfg_attr(test, derive(strum_macros::EnumIter))]
#[non_exhaustive]
pub enum BinaryMixKind {
    /// Freezium potassium formate solution.
    ///
    /// # See Also
    ///
    /// - [FRE Fitting Report](https://coolprop.org/_downloads/34957f16ba277ebf93b5b6c77ba773ef/FRE_fitreport.pdf)
    #[strum(to_string = "FRE", props(min_fraction = "0.19", max_fraction = "0.50"))]
    FRE,

    /// Ice slurry with ethanol.
    ///
    /// # See Also
    ///
    /// - [IceEA Fitting Report](https://coolprop.org/_downloads/e4168abbd58ed6ddde675dd652d4ad03/IceEA_fitreport.pdf)
    #[strum(to_string = "IceEA", props(min_fraction = "0.05", max_fraction = "0.35"))]
    IceEA,

    /// Ice slurry with sodium chloride.
    ///
    /// # See Also
    ///
    /// - [IceNA Fitting Report](https://coolprop.org/_downloads/59f395394a1345b1da409186610afdf6/IceNA_fitreport.pdf)
    #[strum(to_string = "IceNA", props(min_fraction = "0.05", max_fraction = "0.35"))]
    IceNA,

    /// Ice slurry with propylene glycol.
    ///
    /// # See Also
    ///
    /// - [IcePG Fitting Report](https://coolprop.org/_downloads/f9efc1eeca84e7435e3d0552869a3e72/IcePG_fitreport.pdf)
    #[strum(to_string = "IcePG", props(min_fraction = "0.05", max_fraction = "0.35"))]
    IcePG,

    /// Lithium bromide aqueous solution.
    ///
    /// # See Also
    ///
    /// - [LiBr Fitting Report](https://coolprop.org/_downloads/9841afe5a67cf511e1c05fb2c62554e9/LiBr_fitreport.pdf)
    #[strum(to_string = "LiBr", props(min_fraction = "0.00", max_fraction = "0.75"))]
    LiBr,

    /// Ammonia aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MAM Fitting Report](https://coolprop.org/_downloads/55f5945b82e59783f01a223c806ba98a/MAM_fitreport.pdf)
    #[strum(to_string = "MAM", props(min_fraction = "0.00", max_fraction = "0.30"))]
    MAM,

    /// Melinder ammonia aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MAM2 Fitting Report](https://coolprop.org/_downloads/80ceb7a3f0ef19024df7102ede7abf1c/MAM2_fitreport.pdf)
    #[strum(to_string = "MAM2", props(min_fraction = "0.078", max_fraction = "0.236"))]
    MAM2,

    /// Calcium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MCA Fitting Report](https://coolprop.org/_downloads/99c24e500b86d54a8ee06ec42fe88650/MCA_fitreport.pdf)
    #[strum(to_string = "MCA", props(min_fraction = "0.00", max_fraction = "0.30"))]
    MCA,

    /// Melinder calcium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MCA2 Fitting Report](https://coolprop.org/_downloads/7f1f22344947f75279e127d261ed1bb4/MCA2_fitreport.pdf)
    #[strum(to_string = "MCA2", props(min_fraction = "0.09", max_fraction = "0.294"))]
    MCA2,

    /// Ethanol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MEA Fitting Report](https://coolprop.org/_downloads/9766a2a46a5ad683a2421fba9a8bbb00/MEA_fitreport.pdf)
    #[strum(to_string = "MEA", props(min_fraction = "0.00", max_fraction = "0.60"))]
    MEA,

    /// Melinder ethanol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MEA2 Fitting Report](https://coolprop.org/_downloads/8702b193f54b78d69b863cd9a751554b/MEA2_fitreport.pdf)
    #[strum(to_string = "MEA2", props(min_fraction = "0.11", max_fraction = "0.60"))]
    MEA2,

    /// Ethylene glycol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MEG Fitting Report](https://coolprop.org/_downloads/4e6bd34ef1888b4daa1662944ee0ea7e/MEG_fitreport.pdf)
    #[strum(to_string = "MEG", props(min_fraction = "0.00", max_fraction = "0.60"))]
    MEG,

    /// Melinder ethylene glycol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MEG2 Fitting Report](https://coolprop.org/_downloads/eb2feab3610b6184c36a49d7555a9a8b/MEG2_fitreport.pdf)
    #[strum(to_string = "MEG2", props(min_fraction = "0.00", max_fraction = "0.56"))]
    MEG2,

    /// Glycerol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MGL Fitting Report](https://coolprop.org/_downloads/3f422f64ed4d455fc1cf4ea9d008d489/MGL_fitreport.pdf)
    #[strum(to_string = "MGL", props(min_fraction = "0.00", max_fraction = "0.60"))]
    MGL,

    /// Melinder glycerol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MGL2 Fitting Report](https://coolprop.org/_downloads/9129c94c0b61a92d578721eb3244a8d9/MGL2_fitreport.pdf)
    #[strum(to_string = "MGL2", props(min_fraction = "0.195", max_fraction = "0.63"))]
    MGL2,

    /// MIT seawater model.
    ///
    /// # See Also
    ///
    /// - [MITSW Fitting Report](https://coolprop.org/_downloads/83b323e2117a318d6a908a62332755a0/MITSW_fitreport.pdf)
    #[strum(to_string = "MITSW", props(min_fraction = "0.00", max_fraction = "0.12"))]
    MITSW,

    /// Potassium acetate aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MKA Fitting Report](https://coolprop.org/_downloads/25c70020117c037c1bda6b82064cb6a7/MKA_fitreport.pdf)
    #[strum(to_string = "MKA", props(min_fraction = "0.00", max_fraction = "0.45"))]
    MKA,

    /// Melinder potassium acetate aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MKA2 Fitting Report](https://coolprop.org/_downloads/eb05fcec89ff48ef20aa1f42e2f3fcaf/MKA2_fitreport.pdf)
    #[strum(to_string = "MKA2", props(min_fraction = "0.11", max_fraction = "0.41"))]
    MKA2,

    /// Potassium carbonate aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MKC Fitting Report](https://coolprop.org/_downloads/af83599a6bdebd138597d0544fe81250/MKC_fitreport.pdf)
    #[strum(to_string = "MKC", props(min_fraction = "0.00", max_fraction = "0.40"))]
    MKC,

    /// Melinder potassium carbonate aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MKC2 Fitting Report](https://coolprop.org/_downloads/af88aff662b6e97de038fe5ab1099d56/MKC2_fitreport.pdf)
    #[strum(to_string = "MKC2", props(min_fraction = "0.00", max_fraction = "0.39"))]
    MKC2,

    /// Potassium formate aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MKF Fitting Report](https://coolprop.org/_downloads/0a1ac8e2d2b9f530ff25443a274a63a1/MKF_fitreport.pdf)
    #[strum(to_string = "MKF", props(min_fraction = "0.00", max_fraction = "0.48"))]
    MKF,

    /// Lithium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MLI Fitting Report](https://coolprop.org/_downloads/52820bc9842eaa443aae3ff6fbad9c6f/MLI_fitreport.pdf)
    #[strum(to_string = "MLI", props(min_fraction = "0.00", max_fraction = "0.24"))]
    MLI,

    /// Methanol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MMA Fitting Report](https://coolprop.org/_downloads/cd121df9ebf7251a0e4d20ded28c4a7f/MMA_fitreport.pdf)
    #[strum(to_string = "MMA", props(min_fraction = "0.00", max_fraction = "0.60"))]
    MMA,

    /// Melinder methanol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MMA2 Fitting Report](https://coolprop.org/_downloads/ac5e575a586e468e1df740bba389068a/MMA2_fitreport.pdf)
    #[strum(to_string = "MMA2", props(min_fraction = "0.078", max_fraction = "0.474"))]
    MMA2,

    /// Magnesium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MMG Fitting Report](https://coolprop.org/_downloads/65b64f4f312d7711f888d48e78607307/MMG_fitreport.pdf)
    #[strum(to_string = "MMG", props(min_fraction = "0.00", max_fraction = "0.30"))]
    MMG,

    /// Melinder magnesium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MMG2 Fitting Report](https://coolprop.org/_downloads/3f60e26eeef0be3d41f2bf5410c6456e/MMG2_fitreport.pdf)
    #[strum(to_string = "MMG2", props(min_fraction = "0.00", max_fraction = "0.205"))]
    MMG2,

    /// Sodium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MNA Fitting Report](https://coolprop.org/_downloads/70b1723cc03bf11236be1da5364ad2a3/MNA_fitreport.pdf)
    #[strum(to_string = "MNA", props(min_fraction = "0.00", max_fraction = "0.23"))]
    MNA,

    /// Melinder sodium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MNA2 Fitting Report](https://coolprop.org/_downloads/42a537083fe286eb02364dea3ee11688/MNA2_fitreport.pdf)
    #[strum(to_string = "MNA2", props(min_fraction = "0.00", max_fraction = "0.23"))]
    MNA2,

    /// Propylene glycol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MPG Fitting Report](https://coolprop.org/_downloads/15da2eff4264ab41969c2288a2fd7a14/MPG_fitreport.pdf)
    #[strum(to_string = "MPG", props(min_fraction = "0.00", max_fraction = "0.60"))]
    MPG,

    /// Melinder propylene glycol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [MPG2 Fitting Report](https://coolprop.org/_downloads/51fc2618b7bf9df9eece1b789ed1dd76/MPG2_fitreport.pdf)
    #[strum(to_string = "MPG2", props(min_fraction = "0.15", max_fraction = "0.57"))]
    MPG2,

    /// VDI calcium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [VCA Fitting Report](https://coolprop.org/_downloads/3d545447ca28deec34e87f4e2c7372e5/VCA_fitreport.pdf)
    #[strum(to_string = "VCA", props(min_fraction = "0.147", max_fraction = "0.299"))]
    VCA,

    /// VDI potassium carbonate aqueous solution.
    ///
    /// # See Also
    ///
    /// - [VKC Fitting Report](https://coolprop.org/_downloads/f5f494464726eef64bef309a06a231b9/VKC_fitreport.pdf)
    #[strum(to_string = "VKC", props(min_fraction = "0.128", max_fraction = "0.389"))]
    VKC,

    /// VDI methanol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [VMA Fitting Report](https://coolprop.org/_downloads/8fbd3dad595acf18e51ebc9db74bf4db/VMA_fitreport.pdf)
    #[strum(to_string = "VMA", props(min_fraction = "0.10", max_fraction = "0.90"))]
    VMA,

    /// VDI magnesium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [VMG Fitting Report](https://coolprop.org/_downloads/85befc9ba3e20979e025731d8b27461a/VMG_fitreport.pdf)
    #[strum(to_string = "VMG", props(min_fraction = "0.072", max_fraction = "0.206"))]
    VMG,

    /// VDI sodium chloride aqueous solution.
    ///
    /// # See Also
    ///
    /// - [VNA Fitting Report](https://coolprop.org/_downloads/38a80b6ad28ae9ce214391a3c87c962e/VNA_fitreport.pdf)
    #[strum(to_string = "VNA", props(min_fraction = "0.07", max_fraction = "0.231"))]
    VNA,

    /// ASHRAE ethylene glycol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [AEG Fitting Report](https://coolprop.org/_downloads/78e13c7e1ac35bce0c6f3d8da3beb923/AEG_fitreport.pdf)
    #[strum(to_string = "AEG", props(min_fraction = "0.10", max_fraction = "0.60"))]
    AEG,

    /// Antifrogen KF potassium formate solution.
    ///
    /// # See Also
    ///
    /// - [AKF Fitting Report](https://coolprop.org/_downloads/84382d0deabf6c4714e8bce7d785d47c/AKF_fitreport.pdf)
    #[strum(to_string = "AKF", props(min_fraction = "0.40", max_fraction = "1.00"))]
    AKF,

    /// Antifrogen L propylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [AL Fitting Report](https://coolprop.org/_downloads/aa4571c7edf7b7a96d3fd0880cd6ab7e/AL_fitreport.pdf)
    #[strum(to_string = "AL", props(min_fraction = "0.10", max_fraction = "0.60"))]
    AL,

    /// Antifrogen N ethylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [AN Fitting Report](https://coolprop.org/_downloads/c77b6564ae1467f00cc06ee0cdfc96f0/AN_fitreport.pdf)
    #[strum(to_string = "AN", props(min_fraction = "0.10", max_fraction = "0.60"))]
    AN,

    /// ASHRAE propylene glycol aqueous solution.
    ///
    /// # See Also
    ///
    /// - [APG Fitting Report](https://coolprop.org/_downloads/ff81838c5666d41cd5cf3b4cbbdbae99/APG_fitreport.pdf)
    #[strum(to_string = "APG", props(min_fraction = "0.10", max_fraction = "0.60"))]
    APG,

    /// Glykosol N ethylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [GKN Fitting Report](https://coolprop.org/_downloads/608e1caabc90a2a8decbe2c67e2820f5/GKN_fitreport.pdf)
    #[strum(to_string = "GKN", props(min_fraction = "0.10", max_fraction = "0.60"))]
    GKN,

    /// Pekasol 2000 potassium acetate/formate solution.
    ///
    /// # See Also
    ///
    /// - [PK2 Fitting Report](https://coolprop.org/_downloads/f8ea5374d239a80eb1f8bbc028d6e843/PK2_fitreport.pdf)
    #[strum(to_string = "PK2", props(min_fraction = "0.30", max_fraction = "1.00"))]
    PK2,

    /// Pekasol L propylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [PKL Fitting Report](https://coolprop.org/_downloads/6886474c8959679625eb06ab486a039e/PKL_fitreport.pdf)
    #[strum(to_string = "PKL", props(min_fraction = "0.10", max_fraction = "0.60"))]
    PKL,

    /// Zitrec AC corrosion inhibitor solution.
    ///
    /// # See Also
    ///
    /// - [ZAC Fitting Report](https://coolprop.org/_downloads/2eb5c385aa7a082fbf631d7c95cb200b/ZAC_fitreport.pdf)
    #[strum(to_string = "ZAC", props(min_fraction = "0.06", max_fraction = "0.50"))]
    ZAC,

    /// Zitrec FC propylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [ZFC Fitting Report](https://coolprop.org/_downloads/2161e01af1f1fa119bc0a8d285e889f4/ZFC_fitreport.pdf)
    #[strum(to_string = "ZFC", props(min_fraction = "0.30", max_fraction = "0.60"))]
    ZFC,

    /// Zitrec LC propylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [ZLC Fitting Report](https://coolprop.org/_downloads/56d3bcd6e7b9021ac6f75168e4dbfd86/ZLC_fitreport.pdf)
    #[strum(to_string = "ZLC", props(min_fraction = "0.30", max_fraction = "0.70"))]
    ZLC,

    /// Zitrec M ethylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [ZM Fitting Report](https://coolprop.org/_downloads/d56dacbaa99ddd7f467a8e07288d72cd/ZM_fitreport.pdf)
    #[strum(to_string = "ZM", props(min_fraction = "0.00", max_fraction = "1.00"))]
    ZM,

    /// Zitrec MC ethylene glycol solution.
    ///
    /// # See Also
    ///
    /// - [ZMC Fitting Report](https://coolprop.org/_downloads/31e9c35471e97108ec2590b310cfcbfe/ZMC_fitreport.pdf)
    #[strum(to_string = "ZMC", props(min_fraction = "0.30", max_fraction = "0.70"))]
    ZMC,
}

impl BinaryMixKind {
    /// Minimum possible fraction **\[dimensionless, from 0 to 1\]**.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// assert_eq!(BinaryMixKind::MPG.min_fraction(), 0.0);
    /// ```
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "all `BinaryMixKind` variants define a valid `min_fraction` literal"
    )]
    pub fn min_fraction(&self) -> f64 {
        f64::from_str(self.get_str("min_fraction").unwrap()).unwrap()
    }

    /// Maximum possible fraction **\[dimensionless, from 0 to 1\]**.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// assert_eq!(BinaryMixKind::MPG.max_fraction(), 0.6);
    /// ```
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "all `BinaryMixKind` variants define a valid `max_fraction` literal"
    )]
    pub fn max_fraction(&self) -> f64 {
        f64::from_str(self.get_str("max_fraction").unwrap()).unwrap()
    }

    /// Creates and returns a new [`BinaryMix`] instance.
    ///
    /// # Arguments
    ///
    /// - `fraction` -- specified fraction **\[dimensionless, from 0 to 1\]**
    ///
    /// # Errors
    ///
    /// Returns a [`BinaryMixError`] if the fraction is out of the valid range
    /// [[`min_fraction`](BinaryMixKind::min_fraction);
    /// [`max_fraction`](BinaryMixKind::max_fraction)].
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// assert!(BinaryMixKind::MPG.with_fraction(0.4).is_ok());
    /// assert!(BinaryMixKind::MPG.with_fraction(1.0).is_err());
    /// ```
    pub fn with_fraction(self, fraction: f64) -> Result<BinaryMix, BinaryMixError> {
        if !(self.min_fraction()..=self.max_fraction()).contains(&fraction) {
            return Err(BinaryMixError::InvalidFraction {
                specified: fraction,
                min: self.min_fraction(),
                max: self.max_fraction(),
            });
        }
        Ok(BinaryMix { kind: self, fraction })
    }
}

/// [`BinaryMixKind`] with specified fraction _(mass-based or volume-based)_.
///
/// Create instances via [`BinaryMixKind::with_fraction`], which validates that the fraction is
/// within the valid range for the selected kind.
///
/// # Examples
///
/// ```
/// use rfluids::prelude::*;
///
/// let mix = BinaryMixKind::MPG.with_fraction(0.4)?;
/// assert_eq!(mix.kind(), BinaryMixKind::MPG);
/// assert_eq!(mix.fraction(), 0.4);
/// # Ok::<(), rfluids::Error>(())
/// ```
///
/// # [`serde`](https://crates.io/crates/serde) Support
///
/// Enable the `serde` feature to serialize and deserialize `BinaryMix`.
///
/// Serializes as a struct with `kind` and `fraction` fields (sequence/binary formats are also
/// supported), and validates `fraction` via [`BinaryMixKind::with_fraction`] during
/// deserialization:
///
/// ```json
/// {"kind": "MPG", "fraction": 0.4}
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BinaryMix {
    kind: BinaryMixKind,
    fraction: f64,
}

impl BinaryMix {
    /// Specified kind.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mix = BinaryMixKind::MPG.with_fraction(0.4)?;
    /// assert_eq!(mix.kind(), BinaryMixKind::MPG);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub const fn kind(&self) -> BinaryMixKind {
        self.kind
    }

    /// Specified fraction **\[dimensionless, from 0 to 1\]**.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mix = BinaryMixKind::MPG.with_fraction(0.4)?;
    /// assert_eq!(mix.fraction(), 0.4);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub const fn fraction(&self) -> f64 {
        self.fraction
    }
}

impl Display for BinaryMix {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}[{}]", self.kind, self.fraction)
    }
}

#[cfg(feature = "serde")]
crate::serde::impl_serde_str!(BinaryMixKind);

#[cfg(feature = "serde")]
impl serde::Serialize for BinaryMix {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;

        let mut state = serializer.serialize_struct("BinaryMix", 2)?;
        state.serialize_field("kind", &self.kind)?;
        state.serialize_field("fraction", &self.fraction)?;
        state.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for BinaryMix {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor};

        struct BinaryMixVisitor;

        impl<'de> Visitor<'de> for BinaryMixVisitor {
            type Value = BinaryMix;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct BinaryMix")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let kind: BinaryMixKind =
                    seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let fraction: f64 =
                    seq.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                kind.with_fraction(fraction).map_err(de::Error::custom)
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut kind: Option<BinaryMixKind> = None;
                let mut fraction: Option<f64> = None;
                while let Some(key) = map.next_key::<crate::serde::FieldKey<'de>>()? {
                    match key.as_str() {
                        "kind" => {
                            if kind.is_some() {
                                return Err(de::Error::duplicate_field("kind"));
                            }
                            kind = Some(map.next_value()?);
                        }
                        "fraction" => {
                            if fraction.is_some() {
                                return Err(de::Error::duplicate_field("fraction"));
                            }
                            fraction = Some(map.next_value()?);
                        }
                        _ => {
                            let _ = map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let kind = kind.ok_or_else(|| de::Error::missing_field("kind"))?;
                let fraction = fraction.ok_or_else(|| de::Error::missing_field("fraction"))?;
                kind.with_fraction(fraction).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_struct("BinaryMix", &["kind", "fraction"], BinaryMixVisitor)
    }
}

/// Error during creation of [`BinaryMix`].
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum BinaryMixError {
    /// Specified fraction is invalid.
    #[error("specified fraction `{specified:?}` is out of possible range [{min:?}; {max:?}]")]
    InvalidFraction {
        /// Specified value.
        specified: f64,
        /// Minimum possible value.
        min: f64,
        /// Maximum possible value.
        max: f64,
    },
}

#[cfg(test)]
mod tests {
    use rstest::*;
    use strum::IntoEnumIterator;

    use super::{BinaryMixKind::*, *};

    #[rstest]
    #[case(FRE, 0.19, 0.50)]
    #[case(IceEA, 0.05, 0.35)]
    #[case(IceNA, 0.05, 0.35)]
    #[case(IcePG, 0.05, 0.35)]
    #[case(LiBr, 0.00, 0.75)]
    #[case(MAM, 0.00, 0.30)]
    #[case(MAM2, 0.078, 0.236)]
    #[case(MCA, 0.00, 0.30)]
    #[case(MCA2, 0.09, 0.294)]
    #[case(MEA, 0.00, 0.60)]
    #[case(MEA2, 0.11, 0.60)]
    #[case(MEG, 0.00, 0.60)]
    #[case(MEG2, 0.00, 0.56)]
    #[case(MGL, 0.00, 0.60)]
    #[case(MGL2, 0.195, 0.63)]
    #[case(MITSW, 0.00, 0.12)]
    #[case(MKA, 0.00, 0.45)]
    #[case(MKA2, 0.11, 0.41)]
    #[case(MKC, 0.00, 0.40)]
    #[case(MKC2, 0.00, 0.39)]
    #[case(MKF, 0.00, 0.48)]
    #[case(MLI, 0.00, 0.24)]
    #[case(MMA, 0.00, 0.60)]
    #[case(MMA2, 0.078, 0.474)]
    #[case(MMG, 0.00, 0.30)]
    #[case(MMG2, 0.00, 0.205)]
    #[case(MNA, 0.00, 0.23)]
    #[case(MNA2, 0.00, 0.23)]
    #[case(MPG, 0.00, 0.60)]
    #[case(MPG2, 0.15, 0.57)]
    #[case(VCA, 0.147, 0.299)]
    #[case(VKC, 0.128, 0.389)]
    #[case(VMA, 0.10, 0.90)]
    #[case(VMG, 0.072, 0.206)]
    #[case(VNA, 0.07, 0.231)]
    #[case(AEG, 0.10, 0.60)]
    #[case(AKF, 0.40, 1.00)]
    #[case(AL, 0.10, 0.60)]
    #[case(AN, 0.10, 0.60)]
    #[case(APG, 0.10, 0.60)]
    #[case(GKN, 0.10, 0.60)]
    #[case(PK2, 0.30, 1.00)]
    #[case(PKL, 0.10, 0.60)]
    #[case(ZAC, 0.06, 0.50)]
    #[case(ZFC, 0.30, 0.60)]
    #[case(ZLC, 0.30, 0.70)]
    #[case(ZM, 0.00, 1.00)]
    #[case(ZMC, 0.30, 0.70)]
    fn min_max_fractions(
        #[case] sut: BinaryMixKind,
        #[case] expected_min: f64,
        #[case] expected_max: f64,
    ) {
        // When
        let (min, max) = (sut.min_fraction(), sut.max_fraction());

        // Then
        assert_eq!(min, expected_min);
        assert_eq!(max, expected_max);
    }

    #[test]
    fn min_max_fractions_coolprop() {
        use crate::{
            fluid::backend::DefaultBackend,
            io::{FluidInputPair, FluidTrivialParam},
            native::AbstractState,
        };

        for sut in BinaryMixKind::iter() {
            // Given
            let mut state = AbstractState::new(sut.default_backend().name(), sut.as_ref()).unwrap();

            // When
            let expected_min = state.keyed_output(FluidTrivialParam::MinFraction).unwrap();
            let expected_max = state.keyed_output(FluidTrivialParam::MaxFraction).unwrap();
            let t_safe = state.keyed_output(FluidTrivialParam::TMax).unwrap() - 1.0;

            // Then
            assert_eq!(sut.min_fraction(), expected_min, "min_fraction mismatch for `{sut:?}`");
            assert_eq!(sut.max_fraction(), expected_max, "max_fraction mismatch for `{sut:?}`");
            for fraction in [sut.min_fraction(), sut.max_fraction()] {
                state.set_fractions(&[fraction]).unwrap();
                assert!(
                    state.update(FluidInputPair::PT, 10e6, t_safe).is_ok(),
                    "`{sut:?}` failed to update at boundary fraction `{fraction}`"
                );
            }
        }
    }

    #[test]
    fn with_fraction_valid() {
        for kind in BinaryMixKind::iter() {
            // Given
            let min = kind.min_fraction();
            let max = kind.max_fraction();
            let average = min.midpoint(max);

            // When
            let mix1 = kind.with_fraction(min).unwrap();
            let mix2 = kind.with_fraction(average).unwrap();
            let mix3 = kind.with_fraction(max).unwrap();

            // Then
            assert_eq!(mix1.kind(), kind);
            assert_eq!(mix2.kind(), kind);
            assert_eq!(mix3.kind(), kind);
            assert_eq!(mix1.fraction(), min);
            assert_eq!(mix2.fraction(), average);
            assert_eq!(mix3.fraction(), max);
        }
    }

    #[test]
    fn with_fraction_invalid() {
        const DELTA: f64 = 1e-6;
        for kind in BinaryMixKind::iter() {
            // Given
            let too_low = kind.min_fraction() - DELTA;
            let too_high = kind.max_fraction() + DELTA;

            // When
            let res1 = kind.with_fraction(too_low);
            let res2 = kind.with_fraction(too_high);

            // Then
            assert_eq!(
                res1,
                Err(BinaryMixError::InvalidFraction {
                    specified: too_low,
                    min: kind.min_fraction(),
                    max: kind.max_fraction(),
                })
            );
            assert_eq!(
                res2,
                Err(BinaryMixError::InvalidFraction {
                    specified: too_high,
                    min: kind.min_fraction(),
                    max: kind.max_fraction(),
                })
            );
        }
    }

    #[rstest]
    #[case(FRE, "FRE")]
    #[case(IceEA, "IceEA")]
    #[case(IceNA, "IceNA")]
    #[case(IcePG, "IcePG")]
    #[case(LiBr, "LiBr")]
    #[case(MAM, "MAM")]
    #[case(MAM2, "MAM2")]
    #[case(MCA, "MCA")]
    #[case(MCA2, "MCA2")]
    #[case(MEA, "MEA")]
    #[case(MEA2, "MEA2")]
    #[case(MEG, "MEG")]
    #[case(MEG2, "MEG2")]
    #[case(MGL, "MGL")]
    #[case(MGL2, "MGL2")]
    #[case(MITSW, "MITSW")]
    #[case(MKA, "MKA")]
    #[case(MKA2, "MKA2")]
    #[case(MKC, "MKC")]
    #[case(MKC2, "MKC2")]
    #[case(MKF, "MKF")]
    #[case(MLI, "MLI")]
    #[case(MMA, "MMA")]
    #[case(MMA2, "MMA2")]
    #[case(MMG, "MMG")]
    #[case(MMG2, "MMG2")]
    #[case(MNA, "MNA")]
    #[case(MNA2, "MNA2")]
    #[case(MPG, "MPG")]
    #[case(MPG2, "MPG2")]
    #[case(VCA, "VCA")]
    #[case(VKC, "VKC")]
    #[case(VMA, "VMA")]
    #[case(VMG, "VMG")]
    #[case(VNA, "VNA")]
    #[case(AEG, "AEG")]
    #[case(AKF, "AKF")]
    #[case(AL, "AL")]
    #[case(AN, "AN")]
    #[case(APG, "APG")]
    #[case(GKN, "GKN")]
    #[case(PK2, "PK2")]
    #[case(PKL, "PKL")]
    #[case(ZAC, "ZAC")]
    #[case(ZFC, "ZFC")]
    #[case(ZLC, "ZLC")]
    #[case(ZM, "ZM")]
    #[case(ZMC, "ZMC")]
    fn as_str(#[case] sut: BinaryMixKind, #[case] expected: &str) {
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
    #[case("FRE", FRE)]
    #[case("IceEA", IceEA)]
    #[case("IceNA", IceNA)]
    #[case("IcePG", IcePG)]
    #[case("LiBr", LiBr)]
    #[case("MAM", MAM)]
    #[case("MAM2", MAM2)]
    #[case("MCA", MCA)]
    #[case("MCA2", MCA2)]
    #[case("MEA", MEA)]
    #[case("MEA2", MEA2)]
    #[case("MEG", MEG)]
    #[case("MEG2", MEG2)]
    #[case("MGL", MGL)]
    #[case("MGL2", MGL2)]
    #[case("MITSW", MITSW)]
    #[case("MKA", MKA)]
    #[case("MKA2", MKA2)]
    #[case("MKC", MKC)]
    #[case("MKC2", MKC2)]
    #[case("MKF", MKF)]
    #[case("MLI", MLI)]
    #[case("MMA", MMA)]
    #[case("MMA2", MMA2)]
    #[case("MMG", MMG)]
    #[case("MMG2", MMG2)]
    #[case("MNA", MNA)]
    #[case("MNA2", MNA2)]
    #[case("MPG", MPG)]
    #[case("MPG2", MPG2)]
    #[case("VCA", VCA)]
    #[case("VKC", VKC)]
    #[case("VMA", VMA)]
    #[case("VMG", VMG)]
    #[case("VNA", VNA)]
    #[case("AEG", AEG)]
    #[case("AKF", AKF)]
    #[case("AL", AL)]
    #[case("AN", AN)]
    #[case("APG", APG)]
    #[case("GKN", GKN)]
    #[case("PK2", PK2)]
    #[case("PKL", PKL)]
    #[case("ZAC", ZAC)]
    #[case("ZFC", ZFC)]
    #[case("ZLC", ZLC)]
    #[case("ZM", ZM)]
    #[case("ZMC", ZMC)]
    fn from_valid_str(#[case] valid: &str, #[case] expected: BinaryMixKind) {
        // When
        let res1 = BinaryMixKind::from_str(valid).unwrap();
        let res2 = BinaryMixKind::try_from(valid).unwrap();

        // Then
        assert_eq!(res1, expected);
        assert_eq!(res2, expected);
    }

    #[rstest]
    #[case("")]
    #[case("Hello, World!")]
    fn from_invalid_str(#[case] invalid: &str) {
        // When
        let res1 = BinaryMixKind::from_str(invalid);
        let res2 = BinaryMixKind::try_from(invalid);

        // Then
        assert!(res1.is_err());
        assert!(res2.is_err());
    }

    #[test]
    fn hash() {
        use std::{collections::HashSet, hash::Hash};

        use static_assertions::assert_impl_all;

        assert_impl_all!(BinaryMixKind: Hash);

        // Given
        let sut = [MPG, MPG, MEG];

        // When
        let res = HashSet::from(sut);

        // Then
        assert_eq!(res.len(), 2);
    }

    #[test]
    fn display() {
        // Given
        let sut = MPG.with_fraction(0.4).unwrap();

        // When
        let res = sut.to_string();

        // Then
        assert_eq!(res, "MPG[0.4]");
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(MPG, r#""MPG""#)]
    #[case(MEG, r#""MEG""#)]
    #[case(LiBr, r#""LiBr""#)]
    fn serde_kind(#[case] sut: BinaryMixKind, #[case] expected: &str) {
        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: BinaryMixKind = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""mpg""#, MPG)]
    #[case(r#""libr""#, LiBr)]
    fn serde_kind_case_insensitive(#[case] json: &str, #[case] expected: BinaryMixKind) {
        // When
        let res: BinaryMixKind = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""""#)]
    #[case(r#""unknown""#)]
    fn serde_kind_invalid_str(#[case] json: &str) {
        // When
        let res: Result<BinaryMixKind, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_kind_invalid_type() {
        // When
        let res: Result<BinaryMixKind, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde() {
        // Given
        let sut = MPG.with_fraction(0.4).unwrap();

        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: BinaryMix = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, r#"{"kind":"MPG","fraction":0.4}"#);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_unknown_field() {
        // When
        let res: BinaryMix =
            serde_json::from_str(r#"{"kind":"mpg","fraction":0.4,"extra":true}"#).unwrap();

        // Then
        assert_eq!(res, MPG.with_fraction(0.4).unwrap());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"kind":"MPG","fraction":999.0}"#)]
    #[case(r#"{"kind":"MPG","fraction":-0.1}"#)]
    #[case(r#"{"kind":"FRE","fraction":0.1}"#)]
    fn serde_invalid_fraction(#[case] json: &str) {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"fraction":0.4}"#)]
    #[case(r#"{"kind":"MPG"}"#)]
    fn serde_missing_field(#[case] json: &str) {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"kind":"MPG","kind":"MEG","fraction":0.4}"#)]
    #[case(r#"{"kind":"MPG","fraction":0.4,"fraction":0.5}"#)]
    fn serde_duplicate_field(#[case] json: &str) {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"kind":"Unknown","fraction":0.4}"#)]
    #[case(r#"{"kind":"MPG","fraction":"bad"}"#)]
    fn serde_invalid_value(#[case] json: &str) {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("{1:2}")]
    #[case(r#"{"extra":invalid}"#)]
    fn serde_malformed(#[case] json: &str) {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_invalid_type() {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_writer_error() {
        // Given
        let sut = MPG.with_fraction(0.4).unwrap();
        let json = serde_json::to_string(&sut).unwrap();

        // When / Then
        for len in 0..json.len() {
            let mut buf = vec![0u8; len];
            assert!(serde_json::to_writer(buf.as_mut_slice(), &sut).is_err());
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_binary() {
        // Given
        let sut = MPG.with_fraction(0.4).unwrap();

        // When
        let bytes = postcard::to_allocvec(&sut).unwrap();
        let deserialized: BinaryMix = postcard::from_bytes(&bytes).unwrap();

        // Then
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_seq() {
        // When
        let res: BinaryMix = serde_json::from_str(r#"["MPG",0.4]"#).unwrap();

        // Then
        assert_eq!(res, MPG.with_fraction(0.4).unwrap());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("[]")]
    #[case(r#"["MPG"]"#)]
    #[case(r#"["Unknown",0.4]"#)]
    #[case(r#"["MPG","bad"]"#)]
    #[case(r#"["MPG",999.0]"#)]
    fn serde_seq_invalid(#[case] json: &str) {
        // When
        let res: Result<BinaryMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }
}
