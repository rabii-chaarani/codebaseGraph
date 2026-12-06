mod boundary;

use super::{admitted, apply};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

impl PreparedLegacyScope {
    pub(crate) fn recover_publication(
        &mut self,
        owner: Option<&mut LegacySourceOwner>,
        grant: &mut MutationGrant,
        memory: &CleanupMemory,
    ) -> Result<bool, FixedControlError> {
        let Some(plan) = self
            .observation
            .as_ref()
            .and_then(|observation| observation.recovery.as_deref())
        else {
            return Ok(false);
        };
        let _floor = admitted::reserve(&mut self.binding, memory, grant)?;
        let boundary =
            boundary::open(&self.location, &self.paths, &mut self.captured, plan, grant)?;
        let scope = apply::Scope {
            root: &boundary.root,
            gate: &boundary.gate,
            paths: &self.paths.controls,
        };
        apply::recover(scope, plan, owner, &mut self.captured.scratch, grant)
    }
}
