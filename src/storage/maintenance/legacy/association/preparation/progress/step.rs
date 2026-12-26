use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue, LegacyProgress, ReferenceDomain,
    ReplayLegacyCertificates, Stage,
};

use super::{cache, catalog, join};

impl LegacyAssociationPreparation {
    pub(super) fn advance_inner(
        &mut self,
        domain: &ReferenceDomain,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
        certificates: &dyn ReplayLegacyCertificates,
    ) -> Result<LegacyProgress, LegacyIssue> {
        let _floor = memory.reserve(32768)?;
        self.current(domain, memory, cancel)?;
        if self.resume_validation {
            return catalog::verify_resume(self, domain, memory, cancel);
        }
        if let Some(certificate) = self.pending {
            return Ok(LegacyProgress::CacheValidated(certificate));
        }
        match self.stage {
            Stage::Catalog => catalog::prepare(self, domain, memory, cancel),
            Stage::Caches => cache::prepare(self, domain, memory, cancel),
            Stage::Join => join::prepare(self, domain, memory, cancel, certificates),
            Stage::Done => Err(LegacyIssue::Unknown),
        }
    }
}
