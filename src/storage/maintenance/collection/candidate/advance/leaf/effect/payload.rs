mod verify;

use super::Effect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

impl Effect<'_, '_> {
    pub(super) fn unlink_payload(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let leaf = self.plan.leaf;
        grant.check_time()?;
        let payload = self.root.open_existing(&leaf.tombstone())?;
        self.plan.check_payload(&payload)?;
        grant.check_time()?;
        self.root.unlink_file(&leaf.tombstone(), leaf.payload)?;
        *self.changed = true;
        grant.check_time()?;
        self.root.sync_namespace()?;
        #[cfg(all(test, debug_assertions))]
        {
            use crate::storage::maintenance::collection::candidate::{fault, CandidateFault};
            fault::reach(leaf.scope.root, CandidateFault::AfterPayloadUnlink)?;
        }
        Ok(())
    }
}
