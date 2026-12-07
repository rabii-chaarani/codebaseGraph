use super::super::{durable, SourceTransition};
use super::PreparedSourcePublication;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use std::fs::File;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};

impl PreparedSourcePublication {
    pub(in crate::storage::maintenance::legacy::guard::mutation) fn publish_transition(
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
