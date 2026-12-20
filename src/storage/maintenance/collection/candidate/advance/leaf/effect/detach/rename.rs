use super::Effect;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::{budget::MutationGrant, candidate::advance::leaf::error::invalid},
        lifecycle::origin::PAYLOAD_NAME,
    },
};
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
        self.source.directory.rename_no_replace(
            PAYLOAD_NAME,
            self.root,
            &leaf.tombstone(),
            leaf.payload,
            crate::storage::locks::FixedControlKind::File,
        )?;
        *self.changed = true;
        Ok(())
    }
}
