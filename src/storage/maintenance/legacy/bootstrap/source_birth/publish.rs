mod proof;
mod write;

use super::PreparedSourceBirth;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::Record,
};

impl PreparedSourceBirth {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn publish_created(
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
