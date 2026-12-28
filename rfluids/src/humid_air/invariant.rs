use super::{HumidAir, StateResult, request::HumidAirUpdateRequest};
use crate::{io::HumidAirInput, state_variant::StateVariant};

impl<S: StateVariant> HumidAir<S> {
    pub(crate) fn inner_update(
        &mut self,
        input1: HumidAirInput,
        input2: HumidAirInput,
        input3: HumidAirInput,
    ) -> StateResult<()> {
        let request: HumidAirUpdateRequest = (input1, input2, input3).try_into()?;
        let (probe_key, probe_value) = request.probe()?;
        let outputs = self.outputs.get_mut();
        outputs.clear();
        outputs.insert(input1.key(), Ok(input1.value()));
        outputs.insert(input2.key(), Ok(input2.value()));
        outputs.insert(input3.key(), Ok(input3.value()));
        outputs.insert(probe_key, Ok(probe_value));
        self.update_request = Some(request);
        Ok(())
    }
}
