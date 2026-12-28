use super::{FluidParam, Input};

/// [`Fluid`](crate::fluid::Fluid) input parameter with specified value.
///
/// # Examples
///
/// ```
/// use rfluids::prelude::*;
///
/// let pressure = FluidInput::pressure(101_325.0);
/// assert_eq!(pressure.key(), FluidParam::P);
/// assert_eq!(pressure.value(), 101_325.0);
/// ```
pub type FluidInput = Input<FluidParam>;

impl FluidInput {
    /// Mass density **\[kg/m³\]**.
    #[must_use]
    pub const fn density(value: f64) -> Self {
        Self::new(FluidParam::DMass, value)
    }

    /// Mass specific enthalpy **\[J/kg\]**.
    #[must_use]
    pub const fn enthalpy(value: f64) -> Self {
        Self::new(FluidParam::HMass, value)
    }

    /// Mass specific entropy **\[J/kg/K\]**.
    #[must_use]
    pub const fn entropy(value: f64) -> Self {
        Self::new(FluidParam::SMass, value)
    }

    /// Mass specific internal energy **\[J/kg\]**.
    #[must_use]
    pub const fn internal_energy(value: f64) -> Self {
        Self::new(FluidParam::UMass, value)
    }

    /// Molar density **\[mol/m³\]**.
    #[must_use]
    pub const fn molar_density(value: f64) -> Self {
        Self::new(FluidParam::DMolar, value)
    }

    /// Molar specific enthalpy **\[J/mol\]**.
    #[must_use]
    pub const fn molar_enthalpy(value: f64) -> Self {
        Self::new(FluidParam::HMolar, value)
    }

    /// Molar specific entropy **\[J/mol/K\]**.
    #[must_use]
    pub const fn molar_entropy(value: f64) -> Self {
        Self::new(FluidParam::SMolar, value)
    }

    /// Molar specific internal energy **\[J/mol\]**.
    #[must_use]
    pub const fn molar_internal_energy(value: f64) -> Self {
        Self::new(FluidParam::UMolar, value)
    }

    /// Mole-based vapor quality **\[dimensionless, from 0 to 1\]**.
    #[must_use]
    pub const fn molar_quality(value: f64) -> Self {
        Self::new(FluidParam::Q, value)
    }

    /// Pressure **\[Pa\]**.
    #[must_use]
    pub const fn pressure(value: f64) -> Self {
        Self::new(FluidParam::P, value)
    }

    /// Mass-based vapor quality **\[dimensionless, from 0 to 1\]**.
    #[must_use]
    pub const fn quality(value: f64) -> Self {
        Self::new(FluidParam::QMass, value)
    }

    /// Specific volume **\[m³/kg\]**.
    ///
    /// **NB.** It will be converted to the [`density`](Self::density),
    /// since there is no specific [`FluidParam`] for this.
    #[must_use]
    pub const fn specific_volume(value: f64) -> Self {
        Self::density(1.0 / value)
    }

    /// Temperature **\[K\]**.
    #[must_use]
    pub const fn temperature(value: f64) -> Self {
        Self::new(FluidParam::T, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::test_input;

    test_input!(density, key: FluidParam::DMass);
    test_input!(enthalpy, key: FluidParam::HMass);
    test_input!(entropy, key: FluidParam::SMass);
    test_input!(internal_energy, key: FluidParam::UMass);
    test_input!(molar_density, key: FluidParam::DMolar);
    test_input!(molar_enthalpy, key: FluidParam::HMolar);
    test_input!(molar_entropy, key: FluidParam::SMolar);
    test_input!(molar_internal_energy, key: FluidParam::UMolar);
    test_input!(molar_quality, key: FluidParam::Q);
    test_input!(pressure, key: FluidParam::P);
    test_input!(quality, key: FluidParam::QMass);
    test_input!(specific_volume, key: FluidParam::DMass, reciprocal);
    test_input!(temperature, key: FluidParam::T);
}
