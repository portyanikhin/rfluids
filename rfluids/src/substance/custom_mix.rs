use std::{
    collections::HashMap,
    fmt::{Display, Formatter},
};

use super::Pure;
use crate::{
    fluid::backend::DefaultBackend, io::FluidTrivialParam::MolarMass, native::AbstractState,
};

/// [`CustomMix`] kind _(mole-based or mass-based)_.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CustomMixKind {
    /// Mole-based mixture _(with mole fractions)_.
    MoleBased,
    /// Mass-based mixture _(with mass fractions)_.
    MassBased,
}

/// `CoolProp` custom mixture.
///
/// Create instances via [`CustomMix::mole_based`] or [`CustomMix::mass_based`],
/// which validate that at least two unique components are provided, with fractions
/// strictly in `(0, 1)` that sum to `1`.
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
    /// - `components` -- any type convertible into a hash map of components and their _mole_
    ///   fractions **\[dimensionless, exclusive between 0 and 1\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CustomMixError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mole_based = CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]);
    /// assert!(mole_based.is_ok());
    /// ```
    pub fn mole_based(components: impl Into<HashMap<Pure, f64>>) -> Result<Self, CustomMixError> {
        let components = components.into();
        Self::validate(&components)?;
        Ok(Self { kind: CustomMixKind::MoleBased, components })
    }

    /// Creates and returns a new mass-based [`CustomMix`] instance.
    ///
    /// # Arguments
    ///
    /// - `components` -- any type convertible into a hash map of components and their _mass_
    ///   fractions **\[dimensionless, exclusive between 0 and 1\]**
    ///
    /// # Errors
    ///
    /// Returns a [`CustomMixError`] for invalid inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mass_based = CustomMix::mass_based([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)]);
    /// assert!(mass_based.is_ok());
    /// ```
    pub fn mass_based(components: impl Into<HashMap<Pure, f64>>) -> Result<Self, CustomMixError> {
        let components = components.into();
        Self::validate(&components)?;
        Ok(Self { kind: CustomMixKind::MassBased, components })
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
            CustomMixKind::MassBased => {
                let mut components = self.components;
                let mut sum = 0.0;
                for (&pure, fraction) in &mut components {
                    *fraction /= Self::molar_mass(pure);
                    sum += *fraction;
                }
                for fraction in components.values_mut() {
                    *fraction /= sum;
                }
                Self { kind: CustomMixKind::MoleBased, components }
            }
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
        let mix = self.clone().into_mole_based();
        let mut components: Vec<_> = mix.components.into_iter().collect();
        components.sort_by(|left, right| {
            right.1.total_cmp(&left.1).then_with(|| left.0.as_ref().cmp(right.0.as_ref()))
        });
        components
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

    fn molar_mass(component: Pure) -> f64 {
        AbstractState::new(component.default_backend().name(), component.as_ref())
            .unwrap()
            .keyed_output(MolarMass)
            .unwrap()
    }
}

impl Display for CustomMix {
    /// Formats the mixture as its canonical `CoolProp` name using mole fractions.
    ///
    /// Mass-based mixtures are converted to mole fractions internally via `CoolProp`.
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
        let name = self
            .sorted_mole_components()
            .into_iter()
            .map(|(pure, fraction)| format!("{pure}[{fraction}]"))
            .collect::<Vec<_>>()
            .join("&");
        f.write_str(&name)
    }
}

/// Error during creation of [`CustomMix`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum CustomMixError {
    /// The specified components are not enough.
    #[error("at least 2 unique components must be provided")]
    NotEnoughComponents,

    /// Some of the specified fractions are invalid.
    #[error("all of the specified fractions must be exclusive between 0 and 1")]
    InvalidFraction,

    /// The sum of the specified fractions is invalid.
    #[error("the sum of the specified fractions must be equal to 1")]
    InvalidFractionsSum,
}

#[cfg(test)]
mod tests {
    use approx::relative_eq;
    use rstest::*;

    use super::*;

    #[rstest]
    #[case([(Pure::Water, 0.6), (Pure::Ethanol, 0.4)])]
    #[case([(Pure::R32, 0.5), (Pure::R125, 0.5)])]
    fn new_valid_components(#[case] components: impl Into<HashMap<Pure, f64>> + Clone) {
        // When
        let res1 = CustomMix::mole_based(components.clone());
        let res2 = CustomMix::mass_based(components);

        // Then
        assert_eq!(res1.unwrap().kind(), CustomMixKind::MoleBased);
        assert_eq!(res2.unwrap().kind(), CustomMixKind::MassBased);
    }

    #[rstest]
    #[case([(Pure::Water, 0.6)], CustomMixError::NotEnoughComponents)]
    #[case(
        [(Pure::Water, 0.5), (Pure::Water, 0.5)],
        CustomMixError::NotEnoughComponents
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
        #[case] components: impl Into<HashMap<Pure, f64>> + Clone,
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
