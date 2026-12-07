use super::Effect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::advance::leaf::error::invalid;
use crate::storage::maintenance::lifecycle::origin::PAYLOAD_NAME;
use std::fs::File;

impl Effect<'_, '_> {
    pub(super) fn source_payload(
        &self,
        before: u64,
        grant: &mut MutationGrant,
    ) -> Result<File, FixedControlError> {
        if before != self.plan.leaf.source_epoch {
            return Err(invalid());
        }
        grant.check_time()?;
        let payload = self.source.directory.open_existing(PAYLOAD_NAME)?;
        self.plan.check_payload(&payload)?;
        Ok(payload)
    }

    pub(super) fn rename_payload(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let leaf = self.plan.leaf;
        grant.check_time()?;
        self.source.directory.rename_file_no_replace(
            PAYLOAD_NAME,
            self.root,
            &leaf.tombstone(),
            leaf.payload,
        )?;
        *self.changed = true;
        Ok(())
    }
}
