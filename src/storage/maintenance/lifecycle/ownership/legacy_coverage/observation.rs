use crate::storage::locks::FixedControlProblem as Problem;
mod binding;
mod staged;

use super::{
    binding::{open_artifact, require_managed},
    controls::verify_acknowledged,
    ledger_file::load,
};
use crate::storage::locks::{FixedControlError as Error, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

impl ReferenceDomain {
    /// Recognize the still-unactivated generation gate for read continuity.
    pub(crate) fn staged_generation_gate(&self, managed: &RootedDirectory) -> Result<bool, Error> {
        require_managed(self)?;
        let artifact = open_artifact(self)?;
        let mut read = [0; 4096];
        let Some(state) = load(&artifact, &mut read)? else {
            return Ok(false);
        };
        if !(11..=15).contains(&state.ledger.index) {
            return Ok(false);
        }
        let _use_file = binding::verify(self, managed, &artifact, &state)?;
        verify_acknowledged(
            &state.ledger.ids[..state.ledger.index],
            state.ledger.operation,
            managed,
            &artifact,
            || Ok(()),
        )?;
        if !staged::verify(self, &state.ledger, managed, &mut read)? {
            return Ok(false);
        }
        binding::current::verify(self, &state)?;
        Ok(true)
    }
}
