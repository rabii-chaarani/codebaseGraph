mod prove;
mod write;

use super::super::PreparedSourceBirth;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

impl PreparedSourceBirth {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn promote(
        &mut self,
        root: &RootedDirectory,
        state: &File,
        gate: &File,
        owner: &File,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let promotion = self
            .promotion
            .as_ref()
            .ok_or_else(|| invalid(Problem::Changed))?;
        let job = &self.capsule.permission.job;
        prove::require(promotion, root, state, gate, owner, job)?;
        write::publish(state, promotion, job, grant)?;
        self.pending = true;
        Ok(())
    }
}
