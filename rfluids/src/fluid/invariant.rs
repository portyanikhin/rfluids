use std::sync::PoisonError;

use super::{
    Fluid, FluidOutputError, FluidPhaseError, OutputResult, StateResult,
    backend::Backend,
    common::{cached_output, guard},
    request::FluidUpdateRequest,
};
use crate::{
    io::{FluidInput, FluidTrivialParam, Phase},
    native::AbstractState,
    ops::mul,
    state_variant::StateVariant,
    substance::Substance,
};

impl<S: StateVariant> Fluid<S> {
    /// Specified substance.
    #[must_use]
    pub fn substance(&self) -> &Substance {
        &self.substance
    }

    /// Specified `CoolProp` backend.
    #[must_use]
    pub fn backend(&self) -> Backend {
        self.backend_variant
    }

    /// Currently imposed phase used as a hint for future state updates.
    ///
    /// This value reflects phase configuration, not the calculated phase of the current state.
    /// Use [`Fluid::phase`](crate::fluid::Fluid::phase) to retrieve the calculated phase.
    #[must_use]
    pub fn specified_phase(&self) -> Phase {
        self.specified_phase
    }

    /// Acentric factor **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn acentric_factor(&self) -> OutputResult<f64> {
        self.trivial_output(FluidTrivialParam::AcentricFactor)
    }

    /// Critical point mass density **\[kg/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn critical_density(&self) -> OutputResult<f64> {
        let key = FluidTrivialParam::DMassCritical;
        // Due to CoolProp freeze
        if let Substance::PredefinedMix(_) = self.substance {
            return Err(FluidOutputError::UnavailableTrivialOutput(key));
        }
        self.positive_trivial_output(key)
    }

    /// Critical point molar density **\[mol/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn critical_molar_density(&self) -> OutputResult<f64> {
        let key = FluidTrivialParam::DMolarCritical;
        // Due to CoolProp freeze
        if let Substance::PredefinedMix(_) = self.substance {
            return Err(FluidOutputError::UnavailableTrivialOutput(key));
        }
        self.positive_trivial_output(key)
    }

    /// Critical point pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn critical_pressure(&self) -> OutputResult<f64> {
        let key = FluidTrivialParam::PCritical;
        // Due to CoolProp freeze
        if let Substance::PredefinedMix(_) = self.substance {
            return Err(FluidOutputError::UnavailableTrivialOutput(key));
        }
        self.positive_trivial_output(key)
    }

    /// Critical point temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn critical_temperature(&self) -> OutputResult<f64> {
        let key = FluidTrivialParam::TCritical;
        // Due to CoolProp freeze
        if let Substance::PredefinedMix(_) = self.substance {
            return Err(FluidOutputError::UnavailableTrivialOutput(key));
        }
        self.positive_trivial_output(key)
    }

    /// Dipole moment **\[C·m\]**.
    ///
    /// # Notes
    ///
    /// `CoolProp` currently implements dipole moment lookup only for the
    /// [`Refprop`](crate::fluid::backend::BaseBackend::Refprop) backend.
    /// Other backends return [`FluidOutputError::UnavailableTrivialOutput`].
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn dipole_moment(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::DipoleMoment)
    }

    /// Flammability hazard index **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn flammability_hazard(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::FH)
    }

    /// Freezing temperature for incompressible mixtures **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn freezing_temperature(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::TFreeze)
    }

    /// Molar gas constant **\[J/mol/K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available or calculation fails.
    pub fn gas_constant(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::GasConstant)
    }

    /// 20-year global warming potential **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn gwp20(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::GWP20)
    }

    /// 100-year global warming potential **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn gwp100(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::GWP100)
    }

    /// 500-year global warming potential **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn gwp500(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::GWP500)
    }

    /// Health hazard index **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn health_hazard(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::HH)
    }

    /// Maximum pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn max_pressure(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::PMax)
    }

    /// Maximum temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn max_temperature(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::TMax)
    }

    /// Minimum pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn min_pressure(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::PMin)
    }

    /// Minimum temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn min_temperature(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::TMin)
    }

    /// Molar mass **\[kg/mol\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn molar_mass(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::MolarMass)
    }

    /// Ozone depletion potential **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn odp(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::ODP)
    }

    /// Physical hazard index **\[dimensionless\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn physical_hazard(&self) -> OutputResult<f64> {
        self.non_negative_trivial_output(FluidTrivialParam::PH)
    }

    /// Reducing point mass density **\[kg/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn reducing_density(&self) -> OutputResult<f64> {
        mul(self.reducing_molar_density(), self.molar_mass())
    }

    /// Reducing point molar density **\[mol/m³\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn reducing_molar_density(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::DMolarReducing)
    }

    /// Reducing point pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn reducing_pressure(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::PReducing)
    }

    /// Reducing point temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn reducing_temperature(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::TReducing)
    }

    /// Triple point pressure **\[Pa\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn triple_pressure(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::PTriple)
    }

    /// Triple point temperature **\[K\]**.
    ///
    /// # Errors
    ///
    /// Returns a [`FluidOutputError`] if the property is not available for the specified substance.
    pub fn triple_temperature(&self) -> OutputResult<f64> {
        self.positive_trivial_output(FluidTrivialParam::TTriple)
    }

    pub(crate) fn inner_specify_phase(&mut self, phase: Phase) -> Result<(), FluidPhaseError> {
        if phase == Phase::NotImposed {
            self.inner_unspecify_phase();
            return Ok(());
        }
        self.backend_mut().specify_phase(phase)?;
        self.specified_phase = phase;
        Ok(())
    }

    pub(crate) fn inner_unspecify_phase(&mut self) {
        self.backend_mut().unspecify_phase();
        self.specified_phase = Phase::NotImposed;
    }

    pub(crate) fn inner_update(
        &mut self,
        input1: FluidInput,
        input2: FluidInput,
    ) -> StateResult<()> {
        let request = FluidUpdateRequest::try_new(input1, input2, self.specified_phase)?;
        self.backend_mut().update(request.input_pair, request.value1, request.value2)?;
        let outputs = self.outputs.get_mut();
        outputs.clear();
        outputs.insert(input1.key(), Ok(input1.value()));
        outputs.insert(input2.key(), Ok(input2.value()));
        self.update_request = Some(request);
        Ok(())
    }

    pub(crate) fn backend_mut(&mut self) -> &mut AbstractState {
        self.backend.get_mut().unwrap_or_else(PoisonError::into_inner)
    }

    fn positive_trivial_output(&self, key: FluidTrivialParam) -> OutputResult<f64> {
        self.trivial_output(key).and_then(|value| guard(key.into(), value, |x| x > 0.0))
    }

    fn non_negative_trivial_output(&self, key: FluidTrivialParam) -> OutputResult<f64> {
        self.trivial_output(key).and_then(|value| guard(key.into(), value, |x| x >= 0.0))
    }

    fn trivial_output(&self, key: FluidTrivialParam) -> OutputResult<f64> {
        cached_output(&self.trivial_outputs, &self.backend, key, |_| {
            FluidOutputError::UnavailableTrivialOutput(key)
        })
    }
}
