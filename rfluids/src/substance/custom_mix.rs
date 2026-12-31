use std::{
    collections::HashMap,
    fmt::{Display, Formatter, Write},
    sync::LazyLock,
};

use super::Pure;
use crate::{
    cache::OutputCache, fluid::backend::DefaultBackend, io::FluidTrivialParam::MolarMass,
    native::AbstractState,
};

static MOLAR_MASSES: LazyLock<OutputCache<Pure, f64>> = LazyLock::new(OutputCache::new);

/// [`CustomMix`] kind _(mole-based or mass-based)_.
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
/// assert_eq!(CustomMixKind::MoleBased.as_ref(), "mole_based");
/// assert_eq!(CustomMixKind::MoleBased.to_string(), "mole_based");
/// assert_eq!(CustomMixKind::from_str("mole_based"), Ok(CustomMixKind::MoleBased));
/// assert_eq!(CustomMixKind::try_from("MassBased"), Ok(CustomMixKind::MassBased));
/// ```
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
pub enum CustomMixKind {
    /// Mole-based mixture _(with mole fractions)_.
    #[strum(to_string = "mole_based", serialize = "MoleBased")]
    MoleBased,
    /// Mass-based mixture _(with mass fractions)_.
    #[strum(to_string = "mass_based", serialize = "MassBased")]
    MassBased,
}

/// `CoolProp` custom mixture.
///
/// Create instances via [`CustomMix::mole_based`] or [`CustomMix::mass_based`],
/// which validate that at least two unique components are provided without duplicates,
/// with fractions strictly in `(0, 1)` that sum to `1`.
///
/// # Examples
///
/// ```
/// use rfluids::prelude::*;
///
/// let mix = CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)])?;
/// assert_eq!(mix.kind(), CustomMixKind::MoleBased);
/// assert_eq!(mix.components().get(&Pure::Water), Some(&0.8));
/// # Ok::<(), rfluids::Error>(())
/// ```
///
/// # [`serde`](https://crates.io/crates/serde) Support
///
/// Enable the `serde` feature to serialize and deserialize `CustomMix`.
///
/// Serializes as a struct with `kind` and `components` fields (sequence/binary formats are also
/// supported). Component entries are serialized in deterministic order (descending fraction,
/// then alphabetical name). Deserialization validates all mixture invariants, including
/// rejecting duplicate component aliases:
///
/// ```json
/// {"kind": "mole_based", "components": {"Water": 0.8, "Ethanol": 0.2}}
/// ```
///
/// # See Also
///
/// - [Custom Mixtures](https://coolprop.org/fluid_properties/Mixtures.html)
#[derive(Clone, Debug, PartialEq)]
pub struct CustomMix {
    kind: CustomMixKind,
    components: HashMap<Pure, f64>,
}

impl CustomMix {
    /// Creates and returns a new mole-based [`CustomMix`] instance.
    ///
    /// # Arguments
    ///
    /// - `components` -- any type convertible into an iterator of `(Pure, f64)` pairs specifying
    ///   unique components and their _mole_ fractions **\[dimensionless, exclusive between 0 and
    ///   1\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CustomMixError`] if fewer than two components are provided, any component is
    /// duplicated, any fraction is not strictly in `(0, 1)`, or the fractions do not sum to `1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let from_array = CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]);
    /// assert!(from_array.is_ok());
    ///
    /// let from_vec = CustomMix::mole_based(vec![(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]);
    /// assert_eq!(from_vec, from_array);
    /// ```
    pub fn mole_based(
        components: impl IntoIterator<Item = (Pure, f64)>,
    ) -> Result<Self, CustomMixError> {
        Self::new(CustomMixKind::MoleBased, components)
    }

    /// Creates and returns a new mass-based [`CustomMix`] instance.
    ///
    /// # Arguments
    ///
    /// - `components` -- any type convertible into an iterator of `(Pure, f64)` pairs specifying
    ///   unique components and their _mass_ fractions **\[dimensionless, exclusive between 0 and
    ///   1\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CustomMixError`] if fewer than two components are provided, any component is
    /// duplicated, any fraction is not strictly in `(0, 1)`, or the fractions do not sum to `1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let from_array = CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]);
    /// assert!(from_array.is_ok());
    ///
    /// let from_vec = CustomMix::mass_based(vec![(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]);
    /// assert_eq!(from_vec, from_array);
    /// ```
    pub fn mass_based(
        components: impl IntoIterator<Item = (Pure, f64)>,
    ) -> Result<Self, CustomMixError> {
        Self::new(CustomMixKind::MassBased, components)
    }

    /// Converts to a mole-based [`CustomMix`]
    /// _(mass fractions will be converted to mole fractions)_.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mole_based = CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)])?;
    /// assert_eq!(mole_based.clone().into_mole_based(), mole_based);
    ///
    /// let mass_based = CustomMix::mass_based([(Pure::R32, 0.5), (Pure::R125, 0.5)])?;
    /// assert_ne!(mass_based.clone().into_mole_based(), mass_based);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub fn into_mole_based(self) -> Self {
        match self.kind {
            CustomMixKind::MassBased => Self {
                kind: CustomMixKind::MoleBased,
                components: Self::mass_to_mole(&self.components).into_iter().collect(),
            },
            CustomMixKind::MoleBased => self,
        }
    }

    /// Specified kind.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mix = CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)])?;
    /// assert_eq!(mix.kind(), CustomMixKind::MassBased);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub const fn kind(&self) -> CustomMixKind {
        self.kind
    }

    /// Specified components and their fractions.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mix = CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)])?;
    /// assert_eq!(mix.components().get(&Pure::Water), Some(&0.8));
    /// assert_eq!(mix.components().get(&Pure::Ethanol), Some(&0.2));
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    #[must_use]
    pub const fn components(&self) -> &HashMap<Pure, f64> {
        &self.components
    }

    pub(crate) fn sorted_mole_components(&self) -> Vec<(Pure, f64)> {
        let mut components: Vec<_> = match self.kind {
            CustomMixKind::MoleBased => self.components.iter().map(|(&p, &f)| (p, f)).collect(),
            CustomMixKind::MassBased => Self::mass_to_mole(&self.components),
        };
        components.sort_by(|left, right| {
            right.1.total_cmp(&left.1).then_with(|| left.0.as_ref().cmp(right.0.as_ref()))
        });
        components
    }

    fn new(
        kind: CustomMixKind,
        components: impl IntoIterator<Item = (Pure, f64)>,
    ) -> Result<Self, CustomMixError> {
        let iter = components.into_iter();
        let mut map = HashMap::with_capacity(iter.size_hint().0);
        for (pure, fraction) in iter {
            if map.insert(pure, fraction).is_some() {
                return Err(CustomMixError::DuplicateComponent(pure));
            }
        }
        Self::validate(&map)?;
        Ok(Self { kind, components: map })
    }

    fn validate(components: &HashMap<Pure, f64>) -> Result<(), CustomMixError> {
        if components.len() < 2 {
            return Err(CustomMixError::NotEnoughComponents);
        }
        if components.values().any(|&f| !(0.0 < f && f < 1.0)) {
            return Err(CustomMixError::InvalidFraction);
        }
        if (components.values().sum::<f64>() - 1.0).abs() > 1e-6 {
            return Err(CustomMixError::InvalidFractionsSum);
        }
        Ok(())
    }

    fn mass_to_mole(components: &HashMap<Pure, f64>) -> Vec<(Pure, f64)> {
        let mut result: Vec<_> = components
            .iter()
            .map(|(&pure, &fraction)| (pure, fraction / Self::molar_mass(pure)))
            .collect();
        let sum: f64 = result.iter().map(|&(_, fraction)| fraction).sum();
        for (_, fraction) in &mut result {
            *fraction /= sum;
        }
        result
    }

    fn molar_mass(component: Pure) -> f64 {
        MOLAR_MASSES.get_or_compute(component, || {
            AbstractState::new(component.default_backend().name(), component.as_ref())
                .unwrap()
                .keyed_output(MolarMass)
                .unwrap()
        })
    }
}

impl Display for CustomMix {
    /// Formats the mixture as its canonical `CoolProp` name using mole fractions.
    ///
    /// Mass-based mixtures are converted to mole fractions internally via `CoolProp`
    /// (pure-component molar masses are cached after the first lookup).
    /// Components are sorted first by mole fraction in descending order, then by name
    /// in alphabetical order.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mix = CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)])?;
    /// assert_eq!(mix.to_string(), "Water[0.8]&Ethanol[0.2]");
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut name = String::new();
        for (index, (pure, fraction)) in self.sorted_mole_components().into_iter().enumerate() {
            if index > 0 {
                name.push('&');
            }
            let _ = write!(name, "{pure}[{fraction}]");
        }
        f.write_str(&name)
    }
}

#[cfg(feature = "serde")]
crate::serde::impl_serde_str!(CustomMixKind);

#[cfg(feature = "serde")]
impl serde::Serialize for CustomMix {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::{SerializeMap, SerializeStruct};

        struct SortedComponents<'a>(&'a HashMap<Pure, f64>);

        impl serde::Serialize for SortedComponents<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                let mut entries: Vec<(Pure, f64)> =
                    self.0.iter().map(|(&pure, &fraction)| (pure, fraction)).collect();
                entries.sort_by(|left, right| {
                    right.1.total_cmp(&left.1).then_with(|| left.0.as_ref().cmp(right.0.as_ref()))
                });
                let mut map = serializer.serialize_map(Some(entries.len()))?;
                for (pure, fraction) in entries {
                    map.serialize_entry(&pure, &fraction)?;
                }
                map.end()
            }
        }

        let mut state = serializer.serialize_struct("CustomMix", 2)?;
        state.serialize_field("kind", &self.kind)?;
        state.serialize_field("components", &SortedComponents(&self.components))?;
        state.end()
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for CustomMix {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};

        struct ComponentsSeed;

        impl<'de> DeserializeSeed<'de> for ComponentsSeed {
            type Value = Vec<(Pure, f64)>;

            fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct ComponentsVisitor;

                impl<'de> Visitor<'de> for ComponentsVisitor {
                    type Value = Vec<(Pure, f64)>;

                    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                        formatter.write_str("a map of pure components to fractions")
                    }

                    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
                    where
                        A: MapAccess<'de>,
                    {
                        let mut entries = Vec::with_capacity(map.size_hint().unwrap_or(0).min(64));
                        while let Some(entry) = map.next_entry::<Pure, f64>()? {
                            entries.push(entry);
                        }
                        Ok(entries)
                    }
                }

                deserializer.deserialize_map(ComponentsVisitor)
            }
        }

        struct CustomMixVisitor;

        impl<'de> Visitor<'de> for CustomMixVisitor {
            type Value = CustomMix;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct CustomMix")
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let kind: CustomMixKind =
                    seq.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                let components: Vec<(Pure, f64)> = seq
                    .next_element_seed(ComponentsSeed)?
                    .ok_or_else(|| de::Error::invalid_length(1, &self))?;
                CustomMix::new(kind, components).map_err(de::Error::custom)
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut kind: Option<CustomMixKind> = None;
                let mut components: Option<Vec<(Pure, f64)>> = None;
                while let Some(key) = map.next_key::<crate::serde::FieldKey<'de>>()? {
                    match key.as_str() {
                        "kind" => {
                            if kind.is_some() {
                                return Err(de::Error::duplicate_field("kind"));
                            }
                            kind = Some(map.next_value()?);
                        }
                        "components" => {
                            if components.is_some() {
                                return Err(de::Error::duplicate_field("components"));
                            }
                            components = Some(map.next_value_seed(ComponentsSeed)?);
                        }
                        _ => {
                            let _ = map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let kind = kind.ok_or_else(|| de::Error::missing_field("kind"))?;
                let components =
                    components.ok_or_else(|| de::Error::missing_field("components"))?;
                CustomMix::new(kind, components).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_struct("CustomMix", &["kind", "components"], CustomMixVisitor)
    }
}

/// Error during creation of [`CustomMix`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum CustomMixError {
    /// The specified components are not enough.
    #[error("at least 2 unique components must be provided")]
    NotEnoughComponents,

    /// Some of the specified components are duplicated.
    #[error("component `{0:?}` is specified more than once")]
    DuplicateComponent(Pure),

    /// Some of the specified fractions are invalid.
    #[error("all of the specified fractions must be exclusive between 0 and 1")]
    InvalidFraction,

    /// The sum of the specified fractions is invalid.
    #[error("the sum of the specified fractions must be equal to 1")]
    InvalidFractionsSum,
}

#[cfg(test)]
mod tests {
    use std::{collections::VecDeque, str::FromStr, sync::Barrier, thread};

    use approx::relative_eq;
    use rstest::*;

    use super::*;

    #[rstest]
    #[case([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)])]
    #[case([(Pure::R32, 0.5), (Pure::R125, 0.5)])]
    #[case(vec![(Pure::Water, 0.6), (Pure::Ethanol, 0.4)])]
    #[case(VecDeque::from([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]))]
    #[case(HashMap::from([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]))]
    #[case([(Pure::Water, 60.0), (Pure::Ethanol, 40.0)].into_iter().map(|(p, f)| (p, f / 100.0)))]
    #[case([Pure::Water, Pure::Ethanol].into_iter().zip([0.6, 0.4]))]
    fn new_valid_components(#[case] components: impl IntoIterator<Item = (Pure, f64)> + Clone) {
        // When
        let res1 = CustomMix::mole_based(components.clone());
        let res2 = CustomMix::mass_based(components);

        // Then
        assert_eq!(res1.unwrap().kind(), CustomMixKind::MoleBased);
        assert_eq!(res2.unwrap().kind(), CustomMixKind::MassBased);
    }

    #[rstest]
    #[case(std::iter::empty::<(Pure, f64)>(), CustomMixError::NotEnoughComponents)]
    #[case([(Pure::Water, 0.6)], CustomMixError::NotEnoughComponents)]
    #[case(
        [(Pure::Water, 0.5), (Pure::Water, 0.5)],
        CustomMixError::DuplicateComponent(Pure::Water)
    )]
    #[case(
        [(Pure::Water, 0.9), (Pure::Water, 0.6), (Pure::Ethanol, 0.4)],
        CustomMixError::DuplicateComponent(Pure::Water)
    )]
    #[case(
        [(Pure::Water, 0.3), (Pure::Ethanol, 0.4), (Pure::Water, 0.3)],
        CustomMixError::DuplicateComponent(Pure::Water)
    )]
    #[case(
        [(Pure::R32, -0.5), (Pure::R125, 0.5)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, 0.0), (Pure::R125, 1.0)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, -0.0), (Pure::R125, 1.0)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, 0.5), (Pure::R125, 0.5), (Pure::Water, 0.0)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, 1.0), (Pure::R125, 0.1)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, 1.5), (Pure::R125, 0.5)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, f64::NAN), (Pure::R125, 0.5)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, f64::INFINITY), (Pure::R125, 0.5)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, f64::NEG_INFINITY), (Pure::R125, 0.5)],
        CustomMixError::InvalidFraction
    )]
    #[case(
        [(Pure::R32, 0.4), (Pure::R125, 0.4)],
        CustomMixError::InvalidFractionsSum
    )]
    fn new_invalid_components(
        #[case] components: impl IntoIterator<Item = (Pure, f64)> + Clone,
        #[case] expected: CustomMixError,
    ) {
        // When
        let res1 = CustomMix::mole_based(components.clone());
        let res2 = CustomMix::mass_based(components);

        // Then
        assert_eq!(res1, Err(expected.clone()));
        assert_eq!(res2, Err(expected));
    }

    #[test]
    fn duplicate_component_display() {
        // Given
        let sut = CustomMixError::DuplicateComponent(Pure::Water);

        // When
        let res = sut.to_string();

        // Then
        assert_eq!(res, "component `Water` is specified more than once");
    }

    #[test]
    fn into_mole_based_from_mole_based() {
        // Given
        let sut = CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]).unwrap();

        // When
        let res = sut.clone().into_mole_based();

        // Then
        assert_eq!(res, sut);
        assert_eq!(res.kind(), CustomMixKind::MoleBased);
        assert!(matches(&res, [("Water", 0.8), ("Ethanol", 0.2)]));
    }

    #[test]
    fn into_mole_based_from_mass_based() {
        // Given
        let sut = CustomMix::mass_based([(Pure::R32, 0.5), (Pure::R125, 0.5)]).unwrap();

        // When
        let res = sut.clone().into_mole_based();

        // Then
        assert_ne!(res, sut);
        assert_eq!(sut.kind(), CustomMixKind::MassBased);
        assert_eq!(res.kind(), CustomMixKind::MoleBased);
        assert!(matches(&sut, [("R32", 0.5), ("R125", 0.5)]));
        assert!(matches(
            &res,
            [("R32", 0.697_614_699_375_862_4), ("R125", 0.302_385_300_624_137_54)]
        ));
    }

    #[rstest]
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
    #[case(
        CustomMix::mass_based([(Pure::R32, 0.5), (Pure::R125, 0.5)]).unwrap(),
        "R32[0.6976146993758624]&R125[0.30238530062413754]"
    )]
    fn display(#[case] sut: CustomMix, #[case] expected: &str) {
        // When
        let res = sut.to_string();

        // Then
        assert_eq!(res, expected);
    }

    #[test]
    fn molar_mass_cache() {
        // Given
        let sut = CustomMix::mass_based([(Pure::R32, 0.5), (Pure::R125, 0.5)]).unwrap();

        // When
        let first = sut.to_string();
        let second = sut.to_string();
        let mole_based = sut.into_mole_based();

        // Then
        assert!(MOLAR_MASSES.contains_key(&Pure::R32));
        assert!(MOLAR_MASSES.contains_key(&Pure::R125));
        assert_eq!(first, "R32[0.6976146993758624]&R125[0.30238530062413754]");
        assert_eq!(second, first);
        assert_eq!(mole_based.to_string(), first);
    }

    #[test]
    fn thread_safety() {
        // Given
        const THREADS: usize = 8;
        let sut = CustomMix::mass_based([(Pure::Nitrogen, 0.78), (Pure::Oxygen, 0.22)]).unwrap();
        let barrier = Barrier::new(THREADS);

        // When
        let results: Vec<String> = thread::scope(|scope| {
            let handles = (0..THREADS)
                .map(|_| {
                    let sut = &sut;
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        sut.to_string()
                    })
                })
                .collect::<Vec<_>>();
            handles.into_iter().map(|h| h.join().expect("thread should not panic")).collect()
        });

        // Then
        let expected = sut.to_string();
        assert!(MOLAR_MASSES.contains_key(&Pure::Nitrogen));
        assert!(MOLAR_MASSES.contains_key(&Pure::Oxygen));
        for actual in results {
            assert_eq!(actual, expected);
        }
    }

    #[rstest]
    #[case(CustomMixKind::MoleBased, "mole_based")]
    #[case(CustomMixKind::MassBased, "mass_based")]
    fn kind_as_str(#[case] sut: CustomMixKind, #[case] expected: &str) {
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
    #[case(vec!["mole_based", "MoleBased", "MOLE_BASED"], CustomMixKind::MoleBased)]
    #[case(vec!["mass_based", "MassBased", "MASS_BASED"], CustomMixKind::MassBased)]
    fn kind_from_valid_str(#[case] valid: Vec<&str>, #[case] expected: CustomMixKind) {
        for s in valid {
            // When
            let res1 = CustomMixKind::from_str(s).unwrap();
            let res2 = CustomMixKind::try_from(s).unwrap();

            // Then
            assert_eq!(res1, expected);
            assert_eq!(res2, expected);
        }
    }

    #[rstest]
    #[case("")]
    #[case("volume_based")]
    fn kind_from_invalid_str(#[case] invalid: &str) {
        // When
        let err1 = CustomMixKind::from_str(invalid).unwrap_err();
        let err2 = CustomMixKind::try_from(invalid).unwrap_err();

        // Then
        assert_eq!(err1, err2);
        assert_eq!(err1.target(), "CustomMixKind");
        assert_eq!(err1.value(), invalid);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(CustomMixKind::MoleBased, r#""mole_based""#)]
    #[case(CustomMixKind::MassBased, r#""mass_based""#)]
    fn serde_kind(#[case] sut: CustomMixKind, #[case] expected: &str) {
        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: CustomMixKind = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""MoleBased""#, CustomMixKind::MoleBased)]
    #[case(r#""MOLE_BASED""#, CustomMixKind::MoleBased)]
    #[case(r#""MassBased""#, CustomMixKind::MassBased)]
    #[case(r#""MASS_BASED""#, CustomMixKind::MassBased)]
    fn serde_kind_aliases(#[case] json: &str, #[case] expected: CustomMixKind) {
        // When
        let res: CustomMixKind = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#""""#)]
    #[case(r#""volume_based""#)]
    fn serde_kind_invalid_str(#[case] json: &str) {
        // When
        let res: Result<CustomMixKind, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_kind_invalid_type() {
        // When
        let res: Result<CustomMixKind, _> = serde_json::from_str("42");

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        CustomMix::mole_based([(Pure::Ethanol, 0.2), (Pure::Water, 0.8)]).unwrap(),
        r#"{"kind":"mole_based","components":{"Water":0.8,"Ethanol":0.2}}"#
    )]
    #[case(
        CustomMix::mass_based([
            (Pure::Methanol, 0.1),
            (Pure::Ethanol, 0.1),
            (Pure::Water, 0.8),
        ])
        .unwrap(),
        r#"{"kind":"mass_based","components":{"Water":0.8,"Ethanol":0.1,"Methanol":0.1}}"#
    )]
    fn serde(#[case] sut: CustomMix, #[case] expected: &str) {
        // When
        let json = serde_json::to_string(&sut).unwrap();
        let deserialized: CustomMix = serde_json::from_str(&json).unwrap();

        // Then
        assert_eq!(json, expected);
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_unknown_field() {
        // When
        let res: CustomMix = serde_json::from_str(
            r#"{"kind":"mass_based","components":{"H2O":0.6,"Ethanol":0.4},"extra":1}"#,
        )
        .unwrap();

        // Then
        assert_eq!(res, CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"kind":"mole_based","components":{}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Water":1.0}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Water":0.5,"H2O":0.5}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Water":0.9,"water":0.6,"Ethanol":0.4}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Water":0.0,"Ethanol":1.0}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Water":0.4,"Ethanol":0.4}}"#)]
    fn serde_invalid_components(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"components":{"Water":0.8,"Ethanol":0.2}}"#)]
    #[case(r#"{"kind":"mole_based"}"#)]
    fn serde_missing_field(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"kind":"mole_based","kind":"mass_based","components":{"Water":0.8,"Ethanol":0.2}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Water":0.8,"Ethanol":0.2},"components":{"Water":0.6,"Ethanol":0.4}}"#)]
    fn serde_duplicate_field(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(r#"{"kind":"invalid","components":{"Water":0.6,"Ethanol":0.4}}"#)]
    #[case(r#"{"kind":"mole_based","components":{"Unknown":1.0}}"#)]
    fn serde_invalid_value(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("{1:2}")]
    #[case(r#"{"extra":invalid}"#)]
    fn serde_malformed(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("42")]
    #[case(r#"{"kind":"mole_based","components":42}"#)]
    fn serde_invalid_type(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_writer_error() {
        // Given
        let sut = CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap();
        let json = serde_json::to_string(&sut).unwrap();

        // When / Then
        for len in 0..json.len() {
            let mut buf = vec![0u8; len];
            assert!(serde_json::to_writer(buf.as_mut_slice(), &sut).is_err());
        }
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(CustomMix::mole_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap())]
    #[case(CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap())]
    fn serde_binary(#[case] sut: CustomMix) {
        // When
        let bytes = postcard::to_allocvec(&sut).unwrap();
        let deserialized: CustomMix = postcard::from_bytes(&bytes).unwrap();

        // Then
        assert_eq!(deserialized, sut);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case(
        r#"["mole_based",{"Water":0.6,"Ethanol":0.4}]"#,
        CustomMix::mole_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap()
    )]
    #[case(
        r#"["mass_based",{"Water":0.6,"Ethanol":0.4}]"#,
        CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]).unwrap()
    )]
    fn serde_seq(#[case] json: &str, #[case] expected: CustomMix) {
        // When
        let res: CustomMix = serde_json::from_str(json).unwrap();

        // Then
        assert_eq!(res, expected);
    }

    #[cfg(feature = "serde")]
    #[rstest]
    #[case("[]")]
    #[case(r#"["mole_based"]"#)]
    #[case(r#"["invalid",{"Water":0.6,"Ethanol":0.4}]"#)]
    #[case(r#"["mole_based",42]"#)]
    #[case(r#"["mole_based",{"Water":0.5,"H2O":0.5}]"#)]
    #[case(r#"["mole_based",{"Water":0.4,"Ethanol":0.4}]"#)]
    fn serde_seq_invalid(#[case] json: &str) {
        // When
        let res: Result<CustomMix, _> = serde_json::from_str(json);

        // Then
        assert!(res.is_err());
    }

    fn matches(mix: &CustomMix, expected: [(&str, f64); 2]) -> bool {
        mix.components().len() == expected.len()
            && mix
                .components()
                .iter()
                .filter(|component| {
                    expected.iter().any(|exp| {
                        component.0.as_ref() == exp.0 && relative_eq!(*component.1, exp.1)
                    })
                })
                .count()
                == expected.len()
    }
}
