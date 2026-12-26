use crate::storage::maintenance::legacy::association::{
    fixed, CleanupMemory, LegacyAssociationPreparation, LegacyIssue,
};

impl LegacyAssociationPreparation {
    pub(in crate::storage) fn authorize_closed_source(
        &mut self,
        owner: &crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
        memory: &CleanupMemory,
    ) -> Result<(), LegacyIssue> {
        let source = owner.closed_version();
        if owner.is_administrative()
            || !owner.is_current(memory).map_err(fixed)?
            || !matches!(
                source.phase(),
                crate::storage::maintenance::legacy::guard::LegacyPhase::Preparing
                    | crate::storage::maintenance::legacy::guard::LegacyPhase::Retiring
            )
            || source.database_stamp() != Some(self.database_stamp)
            || source.manifest_stamp() != Some(self.manifest_stamp)
            || source.cache_identity() != self.artifact_root.identity()
        {
            return Err(LegacyIssue::Changed);
        }
        // The original destination epoch remains immutable checkpoint data. A
        // genuinely closed source has its own retained version; unrelated live
        // destination producers do not mutate that closed bundle.
        self.closed_source_authorized = true;
        Ok(())
    }
}
