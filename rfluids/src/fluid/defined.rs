// cSpell:disable

use super::{
    Fluid, FluidOutputError, FluidPhaseError, FluidStateError, FluidUpdateOutputError,
    OutputResult, StateResult,
    common::{cached_output, guard},
    request::FluidUpdateRequest,
};
use crate::{
    io::{FluidInput, FluidParam, Phase},
    ops::div,
};

impl Fluid {
    /// Ideal gas Helmholtz energy contribution **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn alpha0(&self) -> OutputResult<f64> {
        self.output(FluidParam::Alpha0)
    }

    /// Residual Helmholtz energy contribution **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn alphar(&self) -> OutputResult<f64> {
        self.output(FluidParam::AlphaR)
    }

    /// Second virial coefficient **\[m³/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn bvirial(&self) -> OutputResult<f64> {
        self.output(FluidParam::BVirial)
    }

    /// Compressibility factor **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn compressibility(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Z)
    }

    /// Thermal conductivity **\[W/m/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn conductivity(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Conductivity)
    }

    /// Third virial coefficient **\[m⁶/mol²\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn cvirial(&self) -> OutputResult<f64> {
        self.output(FluidParam::CVirial)
    }

    /// Derivative of ideal gas Helmholtz energy contribution
    /// with [`delta`](crate::fluid::Fluid::delta) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dalpha0_ddelta_const_tau(&self) -> OutputResult<f64> {
        self.output(FluidParam::DAlpha0DDeltaConstTau)
    }

    /// Second derivative of ideal gas Helmholtz energy contribution
    /// with [`delta`](crate::fluid::Fluid::delta) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn d2alpha0_ddelta2_const_tau(&self) -> OutputResult<f64> {
        self.output(FluidParam::D2Alpha0DDelta2ConstTau)
    }

    /// Third derivative of ideal gas Helmholtz energy contribution
    /// with [`delta`](crate::fluid::Fluid::delta) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn d3alpha0_ddelta3_const_tau(&self) -> OutputResult<f64> {
        self.output(FluidParam::D3Alpha0DDelta3ConstTau)
    }

    /// Derivative of ideal gas Helmholtz energy contribution
    /// with [`tau`](crate::fluid::Fluid::tau) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dalpha0_dtau_const_delta(&self) -> OutputResult<f64> {
        self.output(FluidParam::DAlpha0DTauConstDelta)
    }

    /// Derivative of residual Helmholtz energy contribution
    /// with [`delta`](crate::fluid::Fluid::delta) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dalphar_ddelta_const_tau(&self) -> OutputResult<f64> {
        self.output(FluidParam::DAlphaRDDeltaConstTau)
    }

    /// Derivative of residual Helmholtz energy contribution
    /// with [`tau`](crate::fluid::Fluid::tau) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dalphar_dtau_const_delta(&self) -> OutputResult<f64> {
        self.output(FluidParam::DAlphaRDTauConstDelta)
    }

    /// Derivative of second virial coefficient
    /// with [`temperature`](crate::fluid::Fluid::temperature) **\[m³/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dbvirial_dt(&self) -> OutputResult<f64> {
        self.output(FluidParam::DBVirialDT)
    }

    /// Derivative of third virial coefficient with
    /// [`temperature`](crate::fluid::Fluid::temperature) **\[m⁶/mol²/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dcvirial_dt(&self) -> OutputResult<f64> {
        self.output(FluidParam::DCVirialDT)
    }

    /// Reduced density = [`molar_density`](crate::fluid::Fluid::molar_density) /
    /// [`reducing_molar_density`](crate::fluid::Fluid::reducing_molar_density)
    /// **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn delta(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Delta)
    }

    /// Mass density **\[kg/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn density(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::DMass)
    }

    /// Dynamic viscosity **\[Pa·s\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dynamic_viscosity(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::DynamicViscosity)
    }

    /// Mass specific enthalpy **\[J/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn enthalpy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HMass)
    }

    /// Mass specific entropy **\[J/kg/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn entropy(&self) -> OutputResult<f64> {
        self.output(FluidParam::SMass)
    }

    /// Fundamental derivative of gas dynamics **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn fundamental_derivative_of_gas_dynamics(&self) -> OutputResult<f64> {
        self.output(FluidParam::FundamentalDerivativeOfGasDynamics)
    }

    /// Mass specific Gibbs energy **\[J/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn gibbs_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::GMass)
    }

    /// Mass specific Helmholtz energy **\[J/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn helmholtz_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HelmholtzMass)
    }

    /// Ideal gas mass specific enthalpy **\[J/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_enthalpy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HMassIdealGas)
    }

    /// Ideal gas mass specific entropy **\[J/kg/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_entropy(&self) -> OutputResult<f64> {
        self.output(FluidParam::SMassIdealGas)
    }

    /// Ideal gas mass specific internal energy **\[J/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_internal_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::UMassIdealGas)
    }

    /// Ideal gas molar specific enthalpy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_molar_enthalpy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HMolarIdealGas)
    }

    /// Ideal gas molar specific entropy **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_molar_entropy(&self) -> OutputResult<f64> {
        self.output(FluidParam::SMolarIdealGas)
    }

    /// Ideal gas molar specific internal energy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_molar_internal_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::UMolarIdealGas)
    }

    /// Ideal gas molar specific heat at constant pressure **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_molar_specific_heat(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Cp0Molar)
    }

    /// Ideal gas mass specific heat at constant pressure **\[J/kg/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn ideal_gas_specific_heat(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Cp0Mass)
    }

    /// Mass specific internal energy **\[J/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn internal_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::UMass)
    }

    /// Isentropic expansion coefficient **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn isentropic_expansion_coefficient(&self) -> OutputResult<f64> {
        self.output(FluidParam::IsentropicExpansionCoefficient)
    }

    /// Isobaric expansion coefficient **\[1/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn isobaric_expansion_coefficient(&self) -> OutputResult<f64> {
        self.output(FluidParam::IsobaricExpansionCoefficient)
    }

    /// Isothermal compressibility **\[1/Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn isothermal_compressibility(&self) -> OutputResult<f64> {
        self.output(FluidParam::IsothermalCompressibility)
    }

    /// Kinematic viscosity =
    /// [`dynamic_viscosity`](crate::fluid::Fluid::dynamic_viscosity) /
    /// [`density`](crate::fluid::Fluid::density) **\[m²/s\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn kinematic_viscosity(&self) -> OutputResult<f64> {
        div(self.dynamic_viscosity(), self.density())
    }

    /// Molar density **\[mol/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_density(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::DMolar)
    }

    /// Molar specific enthalpy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_enthalpy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HMolar)
    }

    /// Molar specific entropy **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_entropy(&self) -> OutputResult<f64> {
        self.output(FluidParam::SMolar)
    }

    /// Molar specific Gibbs energy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_gibbs_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::GMolar)
    }

    /// Molar specific Helmholtz energy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_helmholtz_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HelmholtzMolar)
    }

    /// Molar specific internal energy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_internal_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::UMolar)
    }

    /// Mole-based vapor quality **\[dimensionless, from 0 to 1\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_quality(&self) -> OutputResult<f64> {
        let key = FluidParam::Q;
        self.output(key).and_then(|value| guard(key.into(), value, |x| (0.0..=1.0).contains(&x)))
    }

    /// Molar specific heat at constant pressure **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_specific_heat(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::CpMolar)
    }

    /// Molar specific heat at constant volume **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn molar_specific_heat_const_volume(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::CvMolar)
    }

    /// Phase state.
    ///
    /// Returns [`Phase::Unknown`] if `CoolProp` fails to calculate the phase or returns an
    /// unrecognized phase code.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.output(FluidParam::Phase)
            .ok()
            .and_then(|value| Phase::try_from(value).ok())
            .unwrap_or(Phase::Unknown)
    }

    /// Phase identification parameter **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn phase_id_param(&self) -> OutputResult<f64> {
        self.output(FluidParam::PIP)
    }

    /// Prandtl number **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn prandtl(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Prandtl)
    }

    /// Pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn pressure(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::P)
    }

    /// Mass-based vapor quality **\[dimensionless, from 0 to 1\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn quality(&self) -> OutputResult<f64> {
        let key = FluidParam::QMass;
        self.output(key).and_then(|value| guard(key.into(), value, |x| (0.0..=1.0).contains(&x)))
    }

    /// Residual molar specific enthalpy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn residual_molar_enthalpy(&self) -> OutputResult<f64> {
        self.output(FluidParam::HMolarResidual)
    }

    /// Residual molar specific entropy **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn residual_molar_entropy(&self) -> OutputResult<f64> {
        self.output(FluidParam::SMolarResidual)
    }

    /// Residual molar specific Gibbs energy **\[J/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn residual_molar_gibbs_energy(&self) -> OutputResult<f64> {
        self.output(FluidParam::GMolarResidual)
    }

    /// Sound speed **\[m/s\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn sound_speed(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::SoundSpeed)
    }

    /// Mass specific heat at constant pressure **\[J/kg/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn specific_heat(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::CpMass)
    }

    /// Mass specific heat at constant volume **\[J/kg/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn specific_heat_const_volume(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::CvMass)
    }

    /// Specific volume = `1` / [`density`](crate::fluid::Fluid::density) **\[m³/kg\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn specific_volume(&self) -> OutputResult<f64> {
        self.density().map(|value| 1.0 / value)
    }

    /// Surface tension **\[N/m\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn surface_tension(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::SurfaceTension)
    }

    /// Reciprocal reduced temperature =
    /// [`reducing_temperature`](crate::fluid::Fluid::reducing_temperature) /
    /// [`temperature`](crate::fluid::Fluid::temperature) **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn tau(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::Tau)
    }

    /// Temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn temperature(&self) -> OutputResult<f64> {
        self.positive_output(FluidParam::T)
    }

    /// Specifies a phase hint for future state updates.
    ///
    /// The current state and cached outputs are not recalculated or invalidated.
    /// Passing [`Phase::NotImposed`] delegates to [`Fluid::unspecify_phase`].
    ///
    /// # Errors
    ///
    /// Returns a [`FluidPhaseError`] if `CoolProp` rejects the specified phase.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = Fluid::from(Pure::Water)
    ///     .in_state(FluidInput::pressure(101_325.0), FluidInput::temperature(293.15))?;
    /// assert_eq!(water.phase(), Phase::Liquid);
    ///
    /// // Impose a phase hint for future state updates without invalidating cached outputs
    /// water.specify_phase(Phase::Gas)?;
    /// assert_eq!(water.specified_phase(), Phase::Gas);
    /// assert_eq!(water.phase(), Phase::Liquid);
    ///
    /// // Subsequent updates use the imposed phase hint
    /// water.update(FluidInput::pressure(101_325.0), FluidInput::temperature(423.15))?;
    /// assert_eq!(water.phase(), Phase::Gas);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::unspecify_phase`](crate::fluid::Fluid::unspecify_phase)
    pub fn specify_phase(&mut self, phase: Phase) -> Result<&mut Self, FluidPhaseError> {
        self.inner_specify_phase(phase)?;
        Ok(self)
    }

    /// Clears the imposed phase hint for future state updates.
    ///
    /// The current state and cached outputs are not recalculated or invalidated.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = Fluid::from(Pure::Water)
    ///     .specify_phase(Phase::Liquid)?
    ///     .in_state(FluidInput::pressure(101_325.0), FluidInput::temperature(293.15))?;
    /// assert_eq!(water.specified_phase(), Phase::Liquid);
    ///
    /// // Clear the imposed phase hint so CoolProp determines the phase automatically
    /// water
    ///     .unspecify_phase()
    ///     .update(FluidInput::pressure(101_325.0), FluidInput::temperature(423.15))?;
    /// assert_eq!(water.specified_phase(), Phase::NotImposed);
    /// assert_eq!(water.phase(), Phase::Gas);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::specify_phase`](crate::fluid::Fluid::specify_phase)
    pub fn unspecify_phase(&mut self) -> &mut Self {
        self.inner_unspecify_phase();
        self
    }

    /// Updates the thermodynamic state in place and returns a mutable reference to itself.
    ///
    /// If the update fails, the previous state, [`specified_phase`](Fluid::specified_phase) hint,
    /// and cached outputs remain unchanged.
    ///
    /// # Arguments
    ///
    /// - `input1` -- first input property
    /// - `input2` -- second input property
    ///
    /// # Errors
    ///
    /// Returns a [`FluidStateError`] for invalid/unsupported inputs or invalid state.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::{fluid::StateResult, prelude::*};
    ///
    /// // After creation, the `Fluid` instance has `Undefined` state variant
    /// let water: Fluid<Undefined> = Fluid::from(Pure::Water);
    ///
    /// // Calling `in_state` will move the initial value and
    /// // perform conversion between `Undefined` and `Defined` state variants
    /// // (since `Defined` is the default state variant, it can be omitted)
    /// let mut water: Fluid =
    ///     water.in_state(FluidInput::pressure(101_325.0), FluidInput::temperature(293.15))?;
    ///
    /// // The `Fluid` instance now has `Defined` state variant
    /// // and its thermodynamic state can be updated in place by calling `update`
    /// // (which returns a mutable reference to the instance)
    /// let same_water_in_new_state: StateResult<&mut Fluid> =
    ///     water.update(FluidInput::pressure(202_650.0), FluidInput::temperature(313.15));
    /// assert!(same_water_in_new_state.is_ok());
    ///
    /// // Calling `in_state` on `Fluid<Defined>` will return
    /// // a new instance in the specified thermodynamic state
    /// let new_water: StateResult<Fluid> =
    ///     water.in_state(FluidInput::pressure(405_300.0), FluidInput::temperature(353.15));
    /// assert!(new_water.is_ok());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::in_state`](crate::fluid::Fluid::in_state)
    pub fn update(&mut self, input1: FluidInput, input2: FluidInput) -> StateResult<&mut Self> {
        let previous_request = self.update_request;
        let current_phase = self.specified_phase;
        if let Err(err) = self.inner_update(input1, input2) {
            self.rollback_update_failure(&err, previous_request, current_phase);
            return Err(err);
        }
        Ok(self)
    }

    /// Updates the thermodynamic state in place and returns one property value.
    ///
    /// This is a fused update-and-query operation. It performs the state update and output
    /// calculation in a single native `CoolProp` call, avoiding the overhead of a separate
    /// property lookup.
    ///
    /// The returned value is the raw `CoolProp` output for the requested parameter, matching
    /// [`AbstractState::keyed_output`](crate::native::AbstractState::keyed_output). Domain guards
    /// applied by individual property getters (for example positivity checks) are not applied.
    ///
    /// If the state update fails, the previous state,
    /// [specified phase](Fluid::specified_phase) hint, and cached outputs remain unchanged.
    /// If the update succeeds but the output calculation fails, the state remains updated.
    ///
    /// # Arguments
    ///
    /// - `input1` -- first input property
    /// - `input2` -- second input property
    /// - `output` -- output property to calculate for the new state
    ///
    /// # Errors
    ///
    /// Returns a [`FluidUpdateOutputError`] for invalid/unsupported inputs, invalid state,
    /// or failed output calculation.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = Fluid::from(Pure::Water)
    ///     .in_state(FluidInput::pressure(101_325.0), FluidInput::temperature(293.15))?;
    /// let density = water.update_with_output(
    ///     FluidInput::pressure(202_650.0),
    ///     FluidInput::temperature(313.15),
    ///     FluidParam::DMass,
    /// )?;
    /// assert!(density > 990.0);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    pub fn update_with_output(
        &mut self,
        input1: FluidInput,
        input2: FluidInput,
        output: FluidParam,
    ) -> Result<f64, FluidUpdateOutputError> {
        let [value] = self.update_with_outputs(input1, input2, [output])?;
        Ok(value)
    }

    /// Updates the thermodynamic state in place and returns several property values.
    ///
    /// Up to five requested outputs are computed together with the state update in a single
    /// native `CoolProp` call. For more than five outputs, the state is updated once and the
    /// remaining outputs are queried from the updated state. Values are returned in the same
    /// order as `outputs`.
    ///
    /// Returned values are raw `CoolProp` outputs for the requested parameters, matching
    /// [`AbstractState::keyed_output`](crate::native::AbstractState::keyed_output). Domain guards
    /// applied by individual property getters (for example positivity checks) are not applied.
    ///
    /// If the state update fails, the previous state,
    /// [specified phase](Fluid::specified_phase) hint, and cached outputs remain unchanged.
    /// If the update succeeds but an output calculation fails, the state and any successfully
    /// calculated outputs remain updated.
    ///
    /// # Arguments
    ///
    /// - `input1` -- first input property
    /// - `input2` -- second input property
    /// - `outputs` -- output properties to calculate for the new state
    ///
    /// # Errors
    ///
    /// Returns a [`FluidUpdateOutputError`] for invalid/unsupported inputs, invalid state,
    /// or failed output calculation.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let mut water = Fluid::from(Pure::Water)
    ///     .in_state(FluidInput::pressure(101_325.0), FluidInput::temperature(293.15))?;
    /// let [density, specific_heat] = water.update_with_outputs(
    ///     FluidInput::pressure(101_325.0),
    ///     FluidInput::temperature(293.15),
    ///     [FluidParam::DMass, FluidParam::CpMass],
    /// )?;
    /// assert!(density > 990.0);
    /// assert!(specific_heat > 4_000.0);
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    pub fn update_with_outputs<const N: usize>(
        &mut self,
        input1: FluidInput,
        input2: FluidInput,
        outputs: [FluidParam; N],
    ) -> Result<[f64; N], FluidUpdateOutputError> {
        if N == 0
            || N > 5
            || outputs.iter().all(|key| *key == input1.key() || *key == input2.key())
        {
            self.update(input1, input2)?;
            let mut values = [0.0; N];
            for (index, key) in outputs.into_iter().enumerate() {
                values[index] = if key == input1.key() {
                    input1.value()
                } else if key == input2.key() {
                    input2.value()
                } else {
                    self.output(key)?
                };
            }
            return Ok(values);
        }
        let request = FluidUpdateRequest::try_new(input1, input2, self.specified_phase)?;
        let previous_request = self.update_request;
        let current_phase = self.specified_phase;
        let native = if N == 1 {
            self.backend_mut()
                .update_and_keyed_output(
                    request.input_pair,
                    request.value1,
                    request.value2,
                    outputs[0],
                )
                .map(|value| {
                    let mut values = [0.0; N];
                    values[0] = value;
                    values
                })
        } else {
            self.backend_mut().update_and_keyed_outputs(
                request.input_pair,
                request.value1,
                request.value2,
                outputs,
            )
        };
        if let Ok(mut values) = native {
            self.outputs.clear();
            self.outputs.insert(input1.key(), Ok(input1.value()));
            self.outputs.insert(input2.key(), Ok(input2.value()));
            for (index, key) in outputs.into_iter().enumerate() {
                let value = if key == input1.key() {
                    input1.value()
                } else if key == input2.key() {
                    input2.value()
                } else {
                    values[index]
                };
                values[index] = value;
                self.outputs.insert(key, Ok(value));
            }
            self.update_request = Some(request);
            Ok(values)
        } else {
            if let Some(prev) = previous_request {
                self.restore_previous_state(prev, current_phase);
            }
            if let Err(err) = self.inner_update(input1, input2) {
                self.rollback_update_failure(&err, previous_request, current_phase);
                return Err(err.into());
            }
            let mut values = [0.0; N];
            for (index, key) in outputs.into_iter().enumerate() {
                values[index] = self.output(key)?;
            }
            Ok(values)
        }
    }

    fn rollback_update_failure(
        &mut self,
        err: &FluidStateError,
        previous_request: Option<FluidUpdateRequest>,
        current_phase: Phase,
    ) {
        if let FluidStateError::UpdateFailed(_) = err {
            if let Some(prev) = previous_request {
                self.restore_previous_state(prev, current_phase);
            }
        }
    }

    fn restore_previous_state(&mut self, prev: FluidUpdateRequest, current_phase: Phase) {
        if current_phase != prev.phase {
            self.inner_specify_phase(prev.phase).unwrap();
        }
        self.backend_mut().update(prev.input_pair, prev.value1, prev.value2).unwrap();
        if current_phase != prev.phase {
            self.inner_specify_phase(current_phase).unwrap();
        }
    }

    /// Returns a new instance in the specified thermodynamic state.
    ///
    /// The new instance preserves the substance, backend, imposed phase hint
    /// ([`specified_phase`](Fluid::specified_phase)), and cached trivial outputs,
    /// while initializing a fresh underlying [`AbstractState`](crate::native::AbstractState).
    ///
    /// # Performance
    ///
    /// Creating a new [`AbstractState`](crate::native::AbstractState) can be expensive,
    /// especially for mixtures and tabular backends (`TTSE`, `BICUBIC`, `SVDSBTL`).
    /// For repeated state calculations (e.g., in loops or solvers), prefer
    /// [`Fluid::update`](crate::fluid::Fluid::update) to reuse the existing handle in place.
    ///
    /// # Arguments
    ///
    /// - `input1` -- first input property
    /// - `input2` -- second input property
    ///
    /// # Errors
    ///
    /// Returns a [`FluidStateError`] for invalid/unsupported inputs or invalid state.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::{fluid::StateResult, prelude::*};
    ///
    /// // After creation, the `Fluid` instance has `Undefined` state variant
    /// let water: Fluid<Undefined> = Fluid::from(Pure::Water);
    ///
    /// // Calling `in_state` will move the initial value and
    /// // perform conversion between `Undefined` and `Defined` state variants
    /// // (since `Defined` is the default state variant, it can be omitted)
    /// let mut water: Fluid =
    ///     water.in_state(FluidInput::pressure(101_325.0), FluidInput::temperature(293.15))?;
    ///
    /// // The `Fluid` instance now has `Defined` state variant
    /// // and its thermodynamic state can be updated in place by calling `update`
    /// // (which returns a mutable reference to the instance)
    /// let same_water_in_new_state: StateResult<&mut Fluid> =
    ///     water.update(FluidInput::pressure(202_650.0), FluidInput::temperature(313.15));
    /// assert!(same_water_in_new_state.is_ok());
    ///
    /// // Calling `in_state` on `Fluid<Defined>` will return
    /// // a new instance in the specified thermodynamic state
    /// let new_water: StateResult<Fluid> =
    ///     water.in_state(FluidInput::pressure(405_300.0), FluidInput::temperature(353.15));
    /// assert!(new_water.is_ok());
    /// # Ok::<(), rfluids::Error>(())
    /// ```
    ///
    /// # See Also
    ///
    /// - [`Fluid::update`](crate::fluid::Fluid::update)
    #[expect(
        clippy::missing_panics_doc,
        reason = "substance, backend, and specified phase were validated when `self` was created"
    )]
    pub fn in_state(&self, input1: FluidInput, input2: FluidInput) -> StateResult<Self> {
        let mut fluid = Fluid::builder()
            .substance(self.substance.clone())
            .backend(self.backend_variant)
            .build()
            .unwrap();
        if self.specified_phase != Phase::NotImposed {
            fluid = fluid.specify_phase(self.specified_phase).unwrap();
        }
        let mut fluid = fluid.in_state(input1, input2)?;
        fluid.trivial_outputs = self.trivial_outputs.clone();
        Ok(fluid)
    }

    fn positive_output(&self, key: FluidParam) -> OutputResult<f64> {
        self.output(key).and_then(|value| guard(key.into(), value, |x| x > 0.0))
    }

    fn output(&self, key: FluidParam) -> OutputResult<f64> {
        cached_output(&self.outputs, &self.backend, key, |e| {
            FluidOutputError::CalculationFailed(key, e)
        })
    }
}

impl Clone for Fluid {
    fn clone(&self) -> Self {
        let request = self.update_request.unwrap();
        let inputs: (FluidInput, FluidInput) = request.into();
        let mut fluid = Fluid::builder()
            .substance(self.substance.clone())
            .backend(self.backend_variant)
            .build()
            .unwrap();
        if request.phase != Phase::NotImposed {
            fluid = fluid.specify_phase(request.phase).unwrap();
        }
        let mut fluid = fluid.in_state(inputs.0, inputs.1).unwrap();
        if self.specified_phase != request.phase {
            fluid.specify_phase(self.specified_phase).unwrap();
        }
        fluid.outputs = self.outputs.clone();
        fluid.trivial_outputs = self.trivial_outputs.clone();
        fluid
    }
}

impl PartialEq for Fluid {
    fn eq(&self, other: &Self) -> bool {
        self.backend_variant == other.backend_variant
            && self.substance == other.substance
            && self.specified_phase == other.specified_phase
            && self.update_request == other.update_request
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::Barrier, thread};

    use rstest::*;

    use super::*;
    use crate::{
        Undefined,
        fluid::backend::{Backend, BaseBackend},
        io::{FluidInputPair, FluidTrivialParam},
        native::{AbstractState, CoolPropError},
        substance::*,
        test::{SutFactory, assert_relative_eq, test_output},
    };

    struct Context {
        pressure: FluidInput,
        temperature: FluidInput,
        water: Pure,
        incomp_water: IncompPure,
        r22: Pure,
        r22_pcsaft: (Pure, BaseBackend),
        r32: Pure,
        r444a: PredefinedMix,
        pg: BinaryMix,
    }

    impl<P> SutFactory<P> for Context
    where
        P: TryInto<Fluid<Undefined>>,
        P::Error: std::fmt::Debug,
    {
        type Sut = Fluid;

        fn sut(&self, payload: P) -> Self::Sut {
            payload.try_into().unwrap().in_state(self.temperature, self.pressure).unwrap()
        }
    }

    impl<S, B> SutFactory<(S, B)> for Context
    where
        S: Into<Substance>,
        B: Into<Backend>,
    {
        type Sut = Fluid;

        fn sut(&self, (substance, backend): (S, B)) -> Self::Sut {
            self.sut(Fluid::builder().substance(substance).backend(backend).build().unwrap())
        }
    }

    #[fixture]
    fn ctx() -> Context {
        Context {
            pressure: FluidInput::pressure(101_325.0),
            temperature: FluidInput::temperature(293.15),
            water: Pure::Water,
            incomp_water: IncompPure::Water,
            r22: Pure::R22,
            r22_pcsaft: (Pure::R22, BaseBackend::PcSaft),
            r32: Pure::R32,
            r444a: PredefinedMix::R444A,
            pg: BinaryMixKind::MPG.with_fraction(0.4).unwrap(),
        }
    }

    test_output!(acentric_factor, water: 0.344_292_084_3, r444a: Err);
    test_output!(critical_density, water: 322.0, r444a: Err, incomp_water: Err);
    test_output!(critical_molar_density, water: 17_873.727_995_609_06, r444a: Err, incomp_water: Err);
    test_output!(critical_pressure, water: 22.064e6, r444a: Err, incomp_water: Err);
    test_output!(critical_temperature, water: 647.096, r444a: Err, incomp_water: Err);
    test_output!(flammability_hazard, water: 0.0, incomp_water: Err);
    test_output!(freezing_temperature, pg: 252.581_754_953_058_38, water: Err);
    test_output!(
        gas_constant,
        water: 8.314_371_357_587,
        incomp_water: Err,
        pg: Err,
        r22_pcsaft: Err
    );
    test_output!(gwp20, r32: 2330.0, water: Err);
    test_output!(gwp100, r32: 675.0, water: Err);
    test_output!(gwp500, r32: 205.0, water: Err);
    test_output!(health_hazard, water: 0.0, incomp_water: Err);
    test_output!(max_pressure, water: 1e9, incomp_water: Err);
    test_output!(max_temperature, water: 2e3, r22_pcsaft: Err);
    test_output!(min_pressure, water: 611.654_800_896_868_4, incomp_water: Err);
    test_output!(min_temperature, water: 273.16, r22_pcsaft: Err);
    test_output!(molar_mass, water: 0.018_015_268, incomp_water: Err);
    test_output!(odp, r22: 0.05, water: Err, incomp_water: Err);
    test_output!(physical_hazard, water: 0.0, incomp_water: Err);
    test_output!(reducing_density, water: 322.0, incomp_water: Err);
    test_output!(reducing_molar_density, water: 17_873.727_995_609_06, incomp_water: Err);
    test_output!(reducing_pressure, water: 22.064e6, incomp_water: Err);
    test_output!(reducing_temperature, water: 647.096, incomp_water: Err);
    test_output!(triple_pressure, water: 611.654_800_896_868_4, incomp_water: Err);
    test_output!(triple_temperature, water: 273.16, incomp_water: Err);
    test_output!(alpha0, water: 9.942_698_150_834_108, pg: Err);
    test_output!(alphar, water: -9.964_888_981_266_709, pg: Err);
    test_output!(bvirial, water: -0.001_357_832_070_614_953_6, pg: Err);
    test_output!(compressibility, water: 0.000_750_269_594_463_781_6, pg: Err);
    test_output!(conductivity, water: 0.598_012_355_523_438);
    test_output!(cvirial, water: -5.326_204_726_542_83e-6, pg: Err);
    test_output!(dalpha0_ddelta_const_tau, water: 0.322_578_334_415_914_1, pg: Err);
    test_output!(d2alpha0_ddelta2_const_tau, water: -0.104_056_781_834_545_31, pg: Err);
    test_output!(d3alpha0_ddelta3_const_tau, water: 0.067_132_926_737_735_53, pg: Err);
    test_output!(dalpha0_dtau_const_delta, water: 8.047_537_051_126_078, pg: Err);
    test_output!(dalphar_ddelta_const_tau, water: -0.322_336_313_699_769_06, pg: Err);
    test_output!(dalphar_dtau_const_delta, water: -7.766_583_487_846_833, pg: Err);
    test_output!(dbvirial_dt, water: 2.496_398_488_386_135_7e-5, pg: Err);
    test_output!(dcvirial_dt, water: 1.860_361_534_926_561e-7, pg: Err);
    test_output!(delta, water: 3.100_022_206_422_184_7, pg: Err);
    test_output!(density, water: 998.207_150_467_928_4);
    test_output!(dynamic_viscosity, water: 0.001_001_596_143_120_594_6);
    test_output!(enthalpy, water: 84_007.300_850_662_8);
    test_output!(entropy, water: 296.462_836_225_179_9);
    test_output!(fundamental_derivative_of_gas_dynamics, water: 3.515_654_313_772_814_5, pg: Err);
    test_output!(gibbs_energy, water: -2_900.779_588_748_779, pg: Err);
    test_output!(helmholtz_energy, water: -3_002.286_575_534_692, pg: Err);
    test_output!(ideal_gas_enthalpy, water: 2.538_662_662_202_245e6, pg: Err);
    test_output!(ideal_gas_entropy, water: 3_609.691_555_818_461, pg: Err);
    test_output!(ideal_gas_internal_energy, water: 2.403_368_645_844_752e6, pg: Err);
    test_output!(ideal_gas_molar_enthalpy, water: 45_734.688_221_166_92, pg: Err);
    test_output!(ideal_gas_molar_entropy, water: 65.029_560_775_406_54, pg: Err);
    test_output!(ideal_gas_molar_internal_energy, water: 43_297.330_257_690_29, pg: Err);
    test_output!(ideal_gas_molar_specific_heat, water: 33.565_699_649_260_64, pg: Err);
    test_output!(ideal_gas_specific_heat, water: 1_863.180_700_351_537, pg: Err);
    test_output!(internal_energy, water: 83_905.793_863_876_88);
    test_output!(isentropic_expansion_coefficient, water: 21_647.280_169_592_654, pg: Err);
    test_output!(isobaric_expansion_coefficient, water: 2.068_062_073_013_346_5e-4, pg: Err);
    test_output!(isothermal_compressibility, water: 4.589_128_995_632_698_5e-10, pg: Err);
    test_output!(kinematic_viscosity, water: 1.003_395_079_519_393_9e-6);
    test_output!(molar_density, water: 55_408.953_697_937_126, pg: Err);
    test_output!(molar_enthalpy, water: 1_513.414_038_781_318_4, pg: Err);
    test_output!(molar_entropy, water: 5.340_857_446_636_725, pg: Err);
    test_output!(molar_gibbs_energy, water: -52.258_321_700_239_044, pg: Err);
    test_output!(molar_helmholtz_energy, water: -54.086_997_271_059_72, pg: Err);
    test_output!(molar_internal_energy, water: 1_511.585_363_210_497_7, pg: Err);
    test_output!(molar_specific_heat, water: 75.376_798_730_939_36, pg: Err);
    test_output!(molar_specific_heat_const_volume, water: 74.883_730_724_235_63, pg: Err);
    test_output!(phase_id_param, water: -14.551_541_389_431_09, pg: Err);
    test_output!(prandtl, water: 7.007_763_685_676_371);
    test_output!(pressure, water: 101_325.000_030_278_93);
    test_output!(residual_molar_enthalpy, water: -44_221.274_182_385_6, pg: Err);
    test_output!(residual_molar_entropy, water: -59.688_703_328_769_79, pg: Err);
    test_output!(residual_molar_gibbs_energy, water: -26_723.530_801_556_73, pg: Err);
    test_output!(sound_speed, water: 1_482.346_174_847_555_6, pg: Err);
    test_output!(specific_heat, water: 4_184.050_924_523_541);
    test_output!(specific_heat_const_volume, water: 4_156.681_472_861_554_5);
    test_output!(specific_volume, water: 1.001_796_069_614_639_7e-3);
    test_output!(tau, water: 2.207_388_708_852_123_6, pg: Err);
    test_output!(temperature, water: 293.15);

    #[rstest]
    fn substance(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let substance = Substance::from(water);
        let sut = ctx.sut(water);

        // When
        let res = sut.substance();

        // Then
        assert_eq!(*res, substance);
    }

    #[rstest]
    #[case(Substance::from(Pure::Water).into_with_default_backend())]
    #[case(Substance::from(IncompPure::Water).into_with_default_backend())]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend())]
    fn dipole_moment_unavailable(ctx: Context, #[case] payload: SubstanceWithBackend) {
        // Given
        let Context { pressure, temperature, .. } = ctx;
        let sut = Fluid::try_from(payload).unwrap().in_state(pressure, temperature).unwrap();

        // When
        let res = sut.dipole_moment();

        // Then
        assert_eq!(
            res,
            Err(FluidOutputError::UnavailableTrivialOutput(FluidTrivialParam::DipoleMoment))
        );
    }

    #[rstest]
    #[case(Substance::from(Pure::Air).into_with_default_backend())]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend())]
    #[case(
        Substance::from(CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]).unwrap())
            .into_with_default_backend()
    )]
    #[case(Substance::from(Pure::nPropane).into_with_backend(BaseBackend::Srk))]
    #[case(Substance::from(Pure::nPropane).into_with_backend(BaseBackend::Pr))]
    fn delta_reducing_point(ctx: Context, #[case] payload: SubstanceWithBackend) {
        // Given
        let Context { pressure, temperature, .. } = ctx;
        let mut raw = AbstractState::try_from(&payload).unwrap();
        raw.update(FluidInputPair::PT, pressure.value(), temperature.value()).unwrap();
        let expected = raw.keyed_output(FluidParam::Delta).unwrap();
        let sut = Fluid::try_from(payload).unwrap().in_state(pressure, temperature).unwrap();

        // When
        let res = sut.delta().unwrap();

        // Then
        assert_relative_eq!(res, expected);
        assert_relative_eq!(
            res,
            sut.molar_density().unwrap() / sut.reducing_molar_density().unwrap()
        );
    }

    #[rstest]
    #[case(Substance::from(Pure::Air).into_with_default_backend())]
    #[case(Substance::from(PredefinedMix::R444A).into_with_default_backend())]
    #[case(
        Substance::from(CustomMix::mole_based([(Pure::Water, 0.8), (Pure::Ethanol, 0.2)]).unwrap())
            .into_with_default_backend()
    )]
    #[case(Substance::from(Pure::nPropane).into_with_backend(BaseBackend::Srk))]
    #[case(Substance::from(Pure::nPropane).into_with_backend(BaseBackend::Pr))]
    fn tau_reducing_point(ctx: Context, #[case] payload: SubstanceWithBackend) {
        // Given
        let Context { pressure, temperature, .. } = ctx;
        let mut raw = AbstractState::try_from(&payload).unwrap();
        raw.update(FluidInputPair::PT, pressure.value(), temperature.value()).unwrap();
        let expected = raw.keyed_output(FluidParam::Tau).unwrap();
        let sut = Fluid::try_from(payload).unwrap().in_state(pressure, temperature).unwrap();

        // When
        let res = sut.tau().unwrap();

        // Then
        assert_relative_eq!(res, expected);
        assert_relative_eq!(res, sut.reducing_temperature().unwrap() / sut.temperature().unwrap());
    }

    #[rstest]
    #[case(
        Substance::from(Pure::Water).into_with_backend(BaseBackend::If97),
        FluidOutputError::CalculationFailed(
            FluidParam::Delta,
            CoolPropError::NonFiniteKeyedOutput { key: u8::from(FluidParam::Delta) }
        )
    )]
    #[case(
        Substance::from(Pure::R22).into_with_backend(BaseBackend::PcSaft),
        FluidOutputError::UnavailableOutput(FluidParam::Delta)
    )]
    #[case(
        Substance::from(IncompPure::Water).into_with_default_backend(),
        FluidOutputError::CalculationFailed(
            FluidParam::Delta,
            CoolPropError::NonFiniteKeyedOutput { key: u8::from(FluidParam::Delta) }
        )
    )]
    fn delta_unavailable_backend(
        ctx: Context,
        #[case] payload: SubstanceWithBackend,
        #[case] expected: FluidOutputError,
    ) {
        // Given
        let Context { pressure, temperature, .. } = ctx;
        let sut = Fluid::try_from(payload).unwrap().in_state(pressure, temperature).unwrap();

        // When
        let res = sut.delta();

        // Then
        assert_eq!(res, Err(expected));
    }

    #[rstest]
    #[case(Substance::from(Pure::Water).into_with_backend(BaseBackend::If97))]
    #[case(Substance::from(Pure::R22).into_with_backend(BaseBackend::PcSaft))]
    #[case(Substance::from(IncompPure::Water).into_with_default_backend())]
    fn tau_unavailable_backend(ctx: Context, #[case] payload: SubstanceWithBackend) {
        // Given
        let Context { pressure, temperature, .. } = ctx;
        let sut = Fluid::try_from(payload).unwrap().in_state(pressure, temperature).unwrap();

        // When
        let res = sut.tau();

        // Then
        assert_eq!(
            res,
            Err(FluidOutputError::CalculationFailed(
                FluidParam::Tau,
                CoolPropError::NonFiniteKeyedOutput { key: u8::from(FluidParam::Tau) }
            ))
        );
    }

    #[rstest]
    fn molar_quality_water(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.molar_quality();

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    fn molar_quality_pg(ctx: Context) {
        // Given
        let Context { pg, .. } = ctx;
        let sut = ctx.sut(pg);

        // When
        let res = sut.molar_quality();

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    fn molar_quality_saturated_water_vapor(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let sut = ctx.sut(water).in_state(pressure, FluidInput::quality(1.0)).unwrap();

        // When
        let res = sut.molar_quality();

        // Then
        assert!(res.is_ok());
        assert_relative_eq!(res.unwrap(), 1.0);
    }

    #[rstest]
    fn molar_quality_two_phase_r407c(ctx: Context) {
        // Given
        let Context { pressure, .. } = ctx;
        let sut = Fluid::try_from(PredefinedMix::R407C)
            .unwrap()
            .in_state(pressure, FluidInput::quality(0.5))
            .unwrap();

        // When
        let res = sut.molar_quality();

        // Then
        assert!(res.is_ok());
        assert_relative_eq!(res.unwrap(), 0.526_497_841_376_168_1);
    }

    #[rstest]
    fn phase_water(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.phase();

        // Then
        assert_eq!(res, Phase::Liquid);
    }

    #[rstest]
    fn phase_water_vapor(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let sut = ctx.sut(water).in_state(pressure, FluidInput::temperature(423.15)).unwrap();

        // When
        let res = sut.phase();

        // Then
        assert_eq!(res, Phase::Gas);
    }

    #[rstest]
    fn phase_pg(ctx: Context) {
        // Given
        let Context { pg, .. } = ctx;
        let sut = ctx.sut(pg);

        // When
        let res = sut.phase();

        // Then
        assert_eq!(res, Phase::Unknown);
    }

    #[rstest]
    fn phase_invalid_output(
        ctx: Context,
        #[values(-1.0, 5.5, 9.0, 255.0, 1e30, f64::NAN, f64::INFINITY, f64::NEG_INFINITY)]
        invalid: f64,
    ) {
        // Given
        let Context { water, .. } = ctx;
        let mut sut = ctx.sut(water);
        sut.outputs.insert(FluidParam::Phase, Ok(invalid));

        // When
        let res = sut.phase();

        // Then
        assert_eq!(res, Phase::Unknown);
    }

    #[rstest]
    fn phase_output_error(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let mut sut = ctx.sut(water);
        sut.outputs.insert(
            FluidParam::Phase,
            Err(FluidOutputError::CalculationFailed(
                FluidParam::Phase,
                CoolPropError::NonFiniteOutput,
            )),
        );

        // When
        let res = sut.phase();

        // Then
        assert_eq!(res, Phase::Unknown);
    }

    #[rstest]
    fn quality_water(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.quality();

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    fn quality_pg(ctx: Context) {
        // Given
        let Context { pg, .. } = ctx;
        let sut = ctx.sut(pg);

        // When
        let res = sut.quality();

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    fn quality_saturated_water_vapor(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let sut = ctx.sut(water).in_state(pressure, FluidInput::quality(1.0)).unwrap();

        // When
        let res = sut.quality();

        // Then
        assert!(res.is_ok());
        assert_relative_eq!(res.unwrap(), 1.0);
    }

    #[rstest]
    fn surface_tension_water(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.surface_tension();

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    fn surface_tension_pg(ctx: Context) {
        // Given
        let Context { pg, .. } = ctx;
        let sut = ctx.sut(pg);

        // When
        let res = sut.surface_tension();

        // Then
        assert!(res.is_err());
    }

    #[rstest]
    fn surface_tension_saturated_water_vapor(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let sut = ctx.sut(water).in_state(pressure, FluidInput::quality(1.0)).unwrap();

        // When
        let res = sut.surface_tension();

        // Then
        assert!(res.is_ok());
        assert_relative_eq!(res.unwrap(), 0.058_925_588_400_728_54);
    }

    #[rstest]
    fn specified_phase_default(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.specified_phase();

        // Then
        assert_eq!(res, Phase::NotImposed);
    }

    #[rstest]
    fn specify_phase(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let mut sut = ctx.sut(water);

        // When
        let res =
            sut.specify_phase(Phase::Liquid).unwrap().in_state(pressure, temperature).unwrap();

        // Then
        assert_eq!(res.specified_phase(), Phase::Liquid);
        assert_eq!(res.phase(), Phase::Liquid);
    }

    #[rstest]
    fn specify_phase_not_imposed(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let mut sut = ctx.sut(water);
        sut.specify_phase(Phase::Liquid).unwrap();

        // When
        let res = sut.specify_phase(Phase::NotImposed).unwrap();

        // Then
        assert_eq!(res.specified_phase(), Phase::NotImposed);
    }

    #[rstest]
    fn specify_phase_pg(ctx: Context) {
        // Given
        let Context { pg, .. } = ctx;
        let mut sut = ctx.sut(pg);

        // When
        let res = sut.specify_phase(Phase::Liquid);

        // Then
        assert_eq!(
            res,
            Err(FluidPhaseError::SpecifyFailed(CoolPropError::Native(
                "Error: This backend does not implement calc_specify_phase function".into()
            )))
        );
    }

    #[rstest]
    fn unspecify_phase(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let mut sut = ctx.sut(water);
        sut.specify_phase(Phase::Liquid).unwrap();

        // When
        let res = sut.unspecify_phase();

        // Then
        assert_eq!(res.specified_phase(), Phase::NotImposed);
    }

    #[rstest]
    fn update_valid_inputs(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let mut sut = ctx.sut(water);

        // When
        let res = sut.update(pressure, temperature);

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    fn update_same_inputs(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let mut sut = ctx.sut(water);

        // When
        let res = sut.update(pressure, pressure);

        // Then
        assert_eq!(res, Err(FluidStateError::InvalidInputPair(pressure.key(), pressure.key())));
    }

    #[rstest]
    fn update_invalid_inputs(ctx: Context) {
        // Given
        let Context { temperature, water, .. } = ctx;
        let infinite_pressure = FluidInput::pressure(f64::INFINITY);
        let mut sut = ctx.sut(water);

        // When
        let res = sut.update(infinite_pressure, temperature);

        // Then
        assert_eq!(res, Err(FluidStateError::InvalidInputValue));
    }

    #[rstest]
    fn update_invalid_state(ctx: Context) {
        // Given
        let Context { temperature, water, .. } = ctx;
        let negative_pressure = FluidInput::pressure(-1.0);
        let mut sut = ctx.sut(water);

        // When
        let res = sut.update(negative_pressure, temperature);

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
    }

    #[rstest]
    fn update_invalid_state_previous_state(ctx: Context) {
        // Given
        let Context { temperature, water, .. } = ctx;
        let reference = ctx.sut(water);
        let expected_density = reference.density().unwrap();
        let expected_entropy = reference.entropy().unwrap();
        let mut sut = ctx.sut(water);
        let expected_enthalpy = sut.enthalpy().unwrap();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(FluidInput::pressure(-1.0), temperature);

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_eq!(sut.enthalpy(), Ok(expected_enthalpy));
        assert_relative_eq!(sut.density().unwrap(), expected_density);
        assert_relative_eq!(sut.entropy().unwrap(), expected_entropy);
        assert_eq!(sut.phase(), Phase::Liquid);
    }

    #[rstest]
    fn update_invalid_state_specified_phase(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let reference = ctx.sut(water);
        let expected_density = reference.density().unwrap();
        let expected_entropy = reference.entropy().unwrap();
        let mut sut = ctx.sut(water);
        let expected_enthalpy = sut.enthalpy().unwrap();
        assert_eq!(sut.phase(), Phase::Liquid);
        sut.specify_phase(Phase::Gas).unwrap();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(pressure, temperature);

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.specified_phase(), Phase::Gas);
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_eq!(sut.phase(), Phase::Liquid);
        assert_eq!(sut.enthalpy(), Ok(expected_enthalpy));
        assert_relative_eq!(sut.density().unwrap(), expected_density);
        assert_relative_eq!(sut.entropy().unwrap(), expected_entropy);
        assert!(sut.update(pressure, temperature).is_err());
        assert!(sut.update(pressure, FluidInput::temperature(423.15)).is_ok());
        assert_eq!(sut.phase(), Phase::Gas);
    }

    #[rstest]
    fn update_invalid_state_imposed_phase(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let reference = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        let expected_density = reference.density().unwrap();
        let mut sut = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(pressure, FluidInput::temperature(-1.0));

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.specified_phase(), Phase::Liquid);
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_eq!(sut.phase(), Phase::Liquid);
        assert_relative_eq!(sut.density().unwrap(), expected_density);
        assert!(sut.density().unwrap() > 900.0);
    }

    #[rstest]
    fn update_invalid_state_after_unspecify_phase(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let reference = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        let expected_density = reference.density().unwrap();
        let mut sut = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        sut.unspecify_phase();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(FluidInput::pressure(-1.0), superheated_t);

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.specified_phase(), Phase::NotImposed);
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_eq!(sut.phase(), Phase::Liquid);
        assert_relative_eq!(sut.density().unwrap(), expected_density);
        assert!(sut.density().unwrap() > 900.0);
        sut.update(pressure, superheated_t).unwrap();
        assert_eq!(sut.phase(), Phase::Gas);
    }

    #[rstest]
    fn update_invalid_state_changed_specified_phase(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let reference = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        let expected_density = reference.density().unwrap();
        let mut sut = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        sut.specify_phase(Phase::Gas).unwrap();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(pressure, temperature);

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.specified_phase(), Phase::Gas);
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_relative_eq!(sut.density().unwrap(), expected_density);
        assert!(sut.density().unwrap() > 900.0);
    }

    #[rstest]
    fn update_invalid_state_pg(ctx: Context) {
        // Given
        let Context { pressure, pg, .. } = ctx;
        let reference = ctx.sut(pg);
        let expected_density = reference.density().unwrap();
        let mut sut = ctx.sut(pg);
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut.update(pressure, FluidInput::temperature(-10.0));

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_relative_eq!(sut.density().unwrap(), expected_density);
    }

    #[rstest]
    fn update_with_output(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let new_pressure = FluidInput::pressure(202_650.0);
        let new_temperature = FluidInput::temperature(313.15);
        let mut reference = ctx.sut(water);
        reference.update(new_pressure, new_temperature).unwrap();
        let expected = reference.pressure().unwrap();
        let mut sut = ctx.sut(water);

        // When
        let res = sut.update_with_output(new_pressure, new_temperature, FluidParam::P).unwrap();

        // Then
        assert_relative_eq!(res, expected);
        assert_relative_eq!(res, 202_650.0);
        assert_relative_eq!(sut.pressure().unwrap(), res);
        assert!(sut.outputs.contains_key(&FluidParam::P));
    }

    #[rstest]
    fn update_with_outputs(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let new_temperature = FluidInput::temperature(313.15);
        let mut reference = ctx.sut(water);
        reference.update(pressure, new_temperature).unwrap();
        let expected_density = reference.density().unwrap();
        let expected_specific_heat = reference.specific_heat().unwrap();
        let mut sut = ctx.sut(water);

        // When
        let [density, specific_heat] = sut
            .update_with_outputs(pressure, new_temperature, [FluidParam::DMass, FluidParam::CpMass])
            .unwrap();

        // Then
        assert_relative_eq!(density, expected_density);
        assert_relative_eq!(specific_heat, expected_specific_heat);
        assert_relative_eq!(sut.density().unwrap(), density);
        assert_relative_eq!(sut.specific_heat().unwrap(), specific_heat);
        assert!(sut.outputs.contains_key(&FluidParam::DMass));
        assert!(sut.outputs.contains_key(&FluidParam::CpMass));
    }

    #[rstest]
    fn update_with_outputs_empty_and_more_than_five(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let new_temperature = FluidInput::temperature(313.15);
        let mut reference = ctx.sut(water);
        reference.update(pressure, new_temperature).unwrap();
        let expected_density = reference.density().unwrap();
        let expected_specific_heat = reference.specific_heat().unwrap();
        let expected_enthalpy = reference.enthalpy().unwrap();
        let expected_entropy = reference.entropy().unwrap();
        let expected_pressure = reference.pressure().unwrap();
        let expected_temperature = reference.temperature().unwrap();
        let mut sut = ctx.sut(water);

        // When
        let empty = sut.update_with_outputs::<0>(pressure, new_temperature, []).unwrap();
        let values = sut
            .update_with_outputs(
                pressure,
                new_temperature,
                [
                    FluidParam::DMass,
                    FluidParam::CpMass,
                    FluidParam::P,
                    FluidParam::HMass,
                    FluidParam::SMass,
                    FluidParam::T,
                ],
            )
            .unwrap();

        // Then
        assert!(empty.is_empty());
        assert_relative_eq!(values[0], expected_density);
        assert_relative_eq!(values[1], expected_specific_heat);
        assert_relative_eq!(values[2], expected_pressure);
        assert_relative_eq!(values[3], expected_enthalpy);
        assert_relative_eq!(values[4], expected_entropy);
        assert_relative_eq!(values[5], expected_temperature);
    }

    #[rstest]
    fn update_with_output_invalid_input_pair(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let mut sut = ctx.sut(water);

        // When
        let res = sut.update_with_output(pressure, pressure, FluidParam::P).unwrap_err();

        // Then
        assert_eq!(
            res,
            FluidUpdateOutputError::State(FluidStateError::InvalidInputPair(
                pressure.key(),
                pressure.key()
            ))
        );
    }

    #[rstest]
    fn update_with_output_invalid_state_previous_state(ctx: Context) {
        // Given
        let Context { temperature, water, .. } = ctx;
        let mut sut = ctx.sut(water);
        let expected_enthalpy = sut.enthalpy().unwrap();
        let expected_request = sut.update_request;
        let expected_outputs = sut.outputs.clone();

        // When
        let res = sut
            .update_with_output(FluidInput::pressure(-1.0), temperature, FluidParam::P)
            .unwrap_err();

        // Then
        assert!(matches!(res, FluidUpdateOutputError::State(FluidStateError::UpdateFailed(_))));
        assert_eq!(sut.update_request, expected_request);
        assert_eq!(sut.outputs, expected_outputs);
        assert_relative_eq!(sut.enthalpy().unwrap(), expected_enthalpy);
        assert_eq!(sut.phase(), Phase::Liquid);
    }

    #[rstest]
    fn update_with_output_unavailable_output(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let new_temperature = FluidInput::temperature(313.15);
        let mut sut = Fluid::builder()
            .substance(water)
            .backend(BaseBackend::If97)
            .build()
            .unwrap()
            .in_state(pressure, temperature)
            .unwrap();

        // When
        let res = sut.update_with_output(pressure, new_temperature, FluidParam::Delta).unwrap_err();

        // Then
        assert_eq!(
            res,
            FluidUpdateOutputError::Output(FluidOutputError::CalculationFailed(
                FluidParam::Delta,
                CoolPropError::NonFiniteKeyedOutput { key: u8::from(FluidParam::Delta) }
            ))
        );
        assert_relative_eq!(sut.pressure().unwrap(), pressure.value());
        assert_relative_eq!(sut.temperature().unwrap(), new_temperature.value());
    }

    #[rstest]
    fn in_state_valid_inputs(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.in_state(pressure, temperature);

        // Then
        assert!(res.is_ok());
    }

    #[rstest]
    fn in_state_same_inputs(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let res = sut.in_state(pressure, pressure);

        // Then
        assert_eq!(res, Err(FluidStateError::InvalidInputPair(pressure.key(), pressure.key())));
    }

    #[rstest]
    fn in_state_invalid_inputs(ctx: Context) {
        // Given
        let Context { temperature, water, .. } = ctx;
        let infinite_pressure = FluidInput::pressure(f64::INFINITY);
        let sut = ctx.sut(water);

        // When
        let res = sut.in_state(infinite_pressure, temperature);

        // Then
        assert_eq!(res, Err(FluidStateError::InvalidInputValue));
    }

    #[rstest]
    fn in_state_invalid_state(ctx: Context) {
        // Given
        let Context { temperature, water, .. } = ctx;
        let negative_pressure = FluidInput::pressure(-1.0);
        let sut = ctx.sut(water);

        // When
        let res = sut.in_state(negative_pressure, temperature);

        // Then
        assert!(matches!(res, Err(FluidStateError::UpdateFailed(_))));
    }

    #[rstest]
    fn clone(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);

        // When
        let clone = sut.clone();

        // Then
        assert_eq!(clone, sut);
        assert_eq!(clone.outputs, sut.outputs);
        assert_eq!(clone.trivial_outputs, sut.trivial_outputs);
    }

    #[rstest]
    fn clone_specified_phase(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let mut sut = ctx.sut(water);
        sut.specify_phase(Phase::Gas).unwrap();

        // When
        let clone = sut.clone();

        // Then
        assert_eq!(clone, sut);
        assert_eq!(clone.outputs, sut.outputs);
        assert_eq!(clone.trivial_outputs, sut.trivial_outputs);
        assert_eq!(clone.specified_phase(), Phase::Gas);
        assert_eq!(clone.phase(), sut.phase());
        assert_relative_eq!(clone.density().unwrap(), sut.density().unwrap());
        assert_relative_eq!(clone.enthalpy().unwrap(), sut.enthalpy().unwrap());
        assert!(clone.density().unwrap() > 900.0);
    }

    #[rstest]
    fn clone_imposed_phase(ctx: Context) {
        // Given
        // Superheated metastable liquid water (without imposed phase, CoolProp solves gas)
        let Context { pressure, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let sut = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();

        // When
        let clone = sut.clone();

        // Then
        assert_eq!(clone, sut);
        assert_eq!(clone.specified_phase(), Phase::Liquid);
        assert_eq!(clone.phase(), Phase::Liquid);
        assert_relative_eq!(clone.density().unwrap(), sut.density().unwrap());
        assert!(clone.density().unwrap() > 900.0);
    }

    #[rstest]
    fn clone_after_unspecify_phase(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let mut sut = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        sut.unspecify_phase();

        // When
        let clone = sut.clone();

        // Then
        assert_eq!(clone, sut);
        assert_eq!(clone.specified_phase(), Phase::NotImposed);
        assert_eq!(clone.phase(), Phase::Liquid);
        assert_relative_eq!(clone.density().unwrap(), sut.density().unwrap());
        assert!(clone.density().unwrap() > 900.0);
    }

    #[rstest]
    fn clone_changed_specified_phase(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let mut sut = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        sut.specify_phase(Phase::Gas).unwrap();

        // When
        let clone = sut.clone();

        // Then
        assert_eq!(clone, sut);
        assert_eq!(clone.specified_phase(), Phase::Gas);
        assert_eq!(clone.phase(), sut.phase());
        assert_relative_eq!(clone.density().unwrap(), sut.density().unwrap());
        assert_relative_eq!(clone.enthalpy().unwrap(), sut.enthalpy().unwrap());
        assert!(clone.density().unwrap() > 900.0);
    }

    #[rstest]
    fn eq_invariant_input_order(ctx: Context) {
        // Given
        let Context { pressure, temperature, water, .. } = ctx;
        let first = Fluid::from(water).in_state(pressure, temperature).unwrap();
        let second = Fluid::from(water).in_state(temperature, pressure).unwrap();

        // Then
        assert_eq!(first, second);
    }

    #[rstest]
    fn eq_cached_outputs(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let first = ctx.sut(water);
        let second = ctx.sut(water);

        // When
        let _ = first.enthalpy().unwrap();
        let _ = first.critical_temperature().unwrap();

        // Then
        assert_ne!(first.outputs, second.outputs);
        assert_ne!(first.trivial_outputs, second.trivial_outputs);
        assert_eq!(first, second);
    }

    #[rstest]
    fn eq_different_input_pairs(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let first = ctx.sut(water);
        let second = Fluid::from(water)
            .in_state(pressure, FluidInput::enthalpy(first.enthalpy().unwrap()))
            .unwrap();

        // Then
        assert_ne!(first, second);
    }

    #[rstest]
    fn eq_different_specified_phases(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let first = ctx.sut(water);
        let mut second = ctx.sut(water);

        // When
        second.specify_phase(Phase::Gas).unwrap();

        // Then
        assert_ne!(first, second);
    }

    #[rstest]
    fn eq_different_imposed_phases(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let superheated_t = FluidInput::temperature(374.15);
        let mut metastable_liquid = Fluid::from(water)
            .specify_phase(Phase::Liquid)
            .unwrap()
            .in_state(pressure, superheated_t)
            .unwrap();
        metastable_liquid.unspecify_phase();
        let gas = Fluid::from(water).in_state(pressure, superheated_t).unwrap();

        // Then
        assert_eq!(metastable_liquid.specified_phase(), Phase::NotImposed);
        assert_eq!(gas.specified_phase(), Phase::NotImposed);
        assert_ne!(metastable_liquid, gas);
        assert_eq!(metastable_liquid.phase(), Phase::Liquid);
        assert_eq!(gas.phase(), Phase::Gas);
    }

    #[rstest]
    fn eq_different_backends(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let heos = ctx.sut((water, BaseBackend::Heos));
        let if97 = ctx.sut((water, BaseBackend::If97));

        // Then
        assert_ne!(heos, if97);
    }

    #[rstest]
    fn output_cache(ctx: Context) {
        // Given
        let Context { water, .. } = ctx;
        let sut = ctx.sut(water);
        assert_eq!(sut.outputs.len(), 2);
        assert!(sut.trivial_outputs.is_empty());

        // When
        let _ = sut.enthalpy().unwrap();
        let _ = sut.delta().unwrap();
        let _ = sut.tau().unwrap();
        let _ = sut.kinematic_viscosity().unwrap();
        let _ = sut.specific_volume().unwrap();
        let _ = sut.reducing_density().unwrap();

        // Then
        assert!(sut.outputs.contains_key(&FluidParam::HMass));
        assert!(sut.outputs.contains_key(&FluidParam::Delta));
        assert!(sut.outputs.contains_key(&FluidParam::Tau));
        assert!(sut.outputs.contains_key(&FluidParam::DMass));
        assert!(sut.outputs.contains_key(&FluidParam::DynamicViscosity));
        assert!(sut.trivial_outputs.contains_key(&FluidTrivialParam::DMolarReducing));
        assert!(sut.trivial_outputs.contains_key(&FluidTrivialParam::MolarMass));
    }

    #[rstest]
    fn update_output_cache(ctx: Context) {
        // Given
        let Context { pressure, water, .. } = ctx;
        let mut sut = ctx.sut(water);
        let initial_enthalpy = sut.enthalpy().unwrap();
        let _ = sut.delta().unwrap();
        let _ = sut.tau().unwrap();
        let _ = sut.reducing_density().unwrap();

        // When
        sut.update(pressure, FluidInput::temperature(313.15)).unwrap();

        // Then
        assert_eq!(sut.outputs.len(), 2);
        assert!(!sut.outputs.contains_key(&FluidParam::HMass));
        assert!(!sut.outputs.contains_key(&FluidParam::Delta));
        assert!(!sut.outputs.contains_key(&FluidParam::Tau));
        assert!(sut.trivial_outputs.contains_key(&FluidTrivialParam::DMolarReducing));
        assert!(sut.trivial_outputs.contains_key(&FluidTrivialParam::MolarMass));
        assert!((sut.enthalpy().unwrap() - initial_enthalpy).abs() > 1e3);
    }

    #[rstest]
    fn thread_safety(ctx: Context) {
        // Given
        const THREADS: usize = 8;
        let Context { water, .. } = ctx;
        let reference = ctx.sut(water);
        let expected = [
            reference.enthalpy().unwrap(),
            reference.density().unwrap(),
            reference.specific_heat().unwrap(),
            reference.critical_temperature().unwrap(),
            reference.delta().unwrap(),
            reference.tau().unwrap(),
            reference.kinematic_viscosity().unwrap(),
            reference.specific_volume().unwrap(),
            reference.reducing_density().unwrap(),
        ];
        let sut = ctx.sut(water);
        let barrier = Barrier::new(THREADS);

        // When
        let results: Vec<[f64; 9]> = thread::scope(|scope| {
            let handles = (0..THREADS)
                .map(|thread_id| {
                    let sut = &sut;
                    let barrier = &barrier;
                    scope.spawn(move || {
                        barrier.wait();
                        let getters: [fn(&Fluid) -> OutputResult<f64>; 9] = [
                            Fluid::enthalpy,
                            Fluid::density,
                            Fluid::specific_heat,
                            Fluid::critical_temperature,
                            Fluid::delta,
                            Fluid::tau,
                            Fluid::kinematic_viscosity,
                            Fluid::specific_volume,
                            Fluid::reducing_density,
                        ];
                        let mut values = [0.0; 9];
                        for pass in 0..2 {
                            for offset in 0..getters.len() {
                                let idx = (thread_id + pass + offset) % getters.len();
                                values[idx] = getters[idx](sut).unwrap();
                            }
                        }
                        values
                    })
                })
                .collect::<Vec<_>>();
            handles.into_iter().map(|h| h.join().expect("reader thread should not panic")).collect()
        });

        // Then
        for actual in results {
            for (actual, expected) in actual.into_iter().zip(expected) {
                assert_relative_eq!(actual, expected);
            }
        }
    }
}
