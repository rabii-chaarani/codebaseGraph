use super::super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::super::maintenance_budget::MutationGrant;
use super::super::super::super::maintenance_controls::CommitFact;
use super::super::{durable, SourceTransition};
use super::PreparedSourcePublication;
use std::fs::File;

impl PreparedSourcePublication {
    pub(in crate::storage::maintenance_legacy_guard::mutation) fn publish_transition(
        &self,
        state: &File,
        update: SourceTransition,
        grant: &mut MutationGrant,
    ) -> Result<CommitFact, FixedControlError> {
        if self.update != update {
            return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
        }
        durable::write_intent(state, &self.intent, grant)?;
        durable::write_slot(state, self.commit.active, &self.slot, grant)?;
        durable::commit_and_clear(state, &self.commit_image, grant)?;
        Ok(self.commit)
    }
}
