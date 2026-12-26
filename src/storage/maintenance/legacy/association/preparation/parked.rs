use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue, Path, ReferenceDomain, ReferenceEpoch,
};

mod closed;
mod handles;
mod state;

impl LegacyAssociationPreparation {
    pub(in crate::storage) fn check_parked_source(
        &self,
        domain: &ReferenceDomain,
        expected: &ReferenceEpoch,
        root: &Path,
        repository: &Path,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
    ) -> Result<(), LegacyIssue> {
        if (!self.closed_source_authorized && self.expected != *expected)
            || self.artifact_root_path != root
            || self.repository != repository
        {
            return Err(LegacyIssue::Changed);
        }
        self.current(domain, memory, cancel)
    }
}
