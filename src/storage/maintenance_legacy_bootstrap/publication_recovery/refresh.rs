use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_bootstrap::{
    LegacySourceOwner, PreparedLegacyScope, PreparedLegacyStagingScope, PreparedSourceObservation,
};

impl PreparedLegacyScope {
    pub(crate) fn refresh_publication_recovery(
        &mut self,
        memory: &CleanupMemory,
        owner: Option<&LegacySourceOwner>,
    ) -> Result<bool, FixedControlError> {
        let held_owner = owner.map(|owner| owner.owner.file());
        self.observation = PreparedSourceObservation::read(
            &self.location.root,
            &self.paths.controls,
            held_owner,
            memory,
        )?;
        Ok(self.publication_recovery_pending())
    }
}

impl PreparedLegacyStagingScope {
    pub(crate) fn refresh_publication_recovery(
        &mut self,
        memory: &CleanupMemory,
        owner: Option<&LegacySourceOwner>,
    ) -> Result<bool, FixedControlError> {
        let held_owner = owner.map(|owner| owner.owner.file());
        self.observation =
            PreparedSourceObservation::read(&self.root, &self.paths, held_owner, memory)?;
        Ok(self.publication_recovery_pending())
    }
}
