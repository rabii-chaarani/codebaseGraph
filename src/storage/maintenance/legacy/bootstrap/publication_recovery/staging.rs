mod boundary;

use super::{admitted, apply};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

impl PreparedLegacyStagingScope {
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
        let scratch = &mut self.scratch;
        let paths = (
            self.root.as_path(),
            self.staging.as_path(),
            self.paths[0].as_path(),
        );
        let boundary = boundary::open(paths, (self.staging_stamp.identity(), plan), scratch)?;
        let scope = apply::Scope {
            root: &boundary.root,
            gate: &boundary.gate,
            paths: &self.paths,
        };
        apply::recover(scope, plan, owner, scratch, grant)
    }
}
