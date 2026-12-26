use super::{missing, Effect, ORIGIN_NAME};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::origin::PAYLOAD_NAME;
use std::fs::File;

impl Effect<'_, '_> {
    pub(super) fn verified_receipt(
        &self,
        grant: &mut MutationGrant,
    ) -> Result<File, FixedControlError> {
        let directory = &self.source.directory;
        grant.check_time()?;
        missing::require(directory, PAYLOAD_NAME)?;
        grant.check_time()?;
        missing::require(self.root, &self.plan.leaf.tombstone())?;
        grant.check_time()?;
        let receipt = directory.open_existing(ORIGIN_NAME)?;
        self.plan.stamp.recheck(&receipt)?;
        Ok(receipt)
    }
}
