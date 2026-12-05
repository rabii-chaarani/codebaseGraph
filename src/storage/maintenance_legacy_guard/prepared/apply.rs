mod custody;

use super::super::super::locks::{FixedControlError, FixedLockedFile, RootedDirectory};
use super::super::super::maintenance_budget::MutationGrant;
use super::super::mutation::durable;
use super::PreparedSourceRecovery;
use std::fs::File;

impl PreparedSourceRecovery {
    pub(in crate::storage) fn apply(
        &self,
        root: &RootedDirectory,
        gate: &FixedLockedFile,
        owner: &FixedLockedFile,
        state: &File,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        self.before.state_stamp.recheck(state)?;
        custody::verify(self, root, gate, owner)?;
        durable::write_slot(state, self.commit.active, &self.slot, grant)?;
        durable::commit_and_clear(state, &self.commit_image, grant)
    }
}
