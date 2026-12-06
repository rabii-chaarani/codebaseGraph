mod proof;
mod write;

use super::PreparedSourceBirth;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_guard::{Binding, Record};
use std::fs::File;

impl PreparedSourceBirth {
    pub(in crate::storage::maintenance_legacy_bootstrap) fn publish_created(
        &mut self,
        root: &RootedDirectory,
        state: &File,
        binding: Binding,
        record: Record,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        proof::verify(&self.capsule, binding, record)?;
        write::publish(root, state, &record.job, &self.capsule_image, grant)?;
        self.pending = true;
        Ok(())
    }
}
