mod checkpoint;
mod finish;
mod rename;

use super::Effect;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

impl Effect<'_, '_> {
    pub(super) fn detach(
        &mut self,
        before: u64,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let _payload = self.source_payload(before, grant)?;
        self.rename_payload(grant)?;
        self.finish_rename(grant)
    }
}
