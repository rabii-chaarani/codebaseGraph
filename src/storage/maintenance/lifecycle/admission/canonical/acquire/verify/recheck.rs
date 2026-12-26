use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, FixedControlScratch, MutationGrant,
};

use super::{configuration, workspace, Observation};

impl Observation<'_> {
    pub(in super::super) fn recheck(
        &mut self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        configuration::require(self, scratch, grant)?;
        self.publisher_binding.check(scratch, grant)?;
        self.worker_state.check(scratch, grant)?;
        for entry in self.locks.iter().flatten() {
            entry.check(scratch, grant)?;
        }
        workspace::require_empty(self, scratch, grant)
    }
}
