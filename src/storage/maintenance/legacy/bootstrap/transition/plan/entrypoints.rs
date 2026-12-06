use super::{prepare, CleanupMemory, FixedControlError, LegacyPhase, LegacySourceOwner};
use {
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

impl PreparedLegacyScope {
    pub(crate) fn prepare_transition(
        &mut self,
        owner: &LegacySourceOwner,
        next: LegacyPhase,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        self.publication = Some(prepare(owner, next, memory)?);
        Ok(())
    }
}

impl PreparedLegacyStagingScope {
    pub(crate) fn prepare_transition(
        &mut self,
        owner: &LegacySourceOwner,
        next: LegacyPhase,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        self.publication = Some(prepare(owner, next, memory)?);
        Ok(())
    }
}
