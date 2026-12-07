use crate::storage::maintenance::legacy::association::{
    CleanupMemory, LegacyAssociationPreparation, LegacyIssue, LegacyProgress, ReferenceDomain,
    ReplayLegacyCertificates, Stage,
};

#[cfg(test)]
use crate::storage::maintenance::legacy::association::NoCertificates;

mod cache;
mod catalog;
mod join;
mod native;
mod pending;
mod step;

impl LegacyAssociationPreparation {
    #[cfg(test)]
    pub(crate) fn advance(
        &mut self,
        domain: &ReferenceDomain,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
    ) -> Result<LegacyProgress, LegacyIssue> {
        self.advance_with_certificates(domain, memory, cancel, &NoCertificates)
    }

    pub(crate) fn advance_with_certificates(
        &mut self,
        domain: &ReferenceDomain,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
        certificates: &dyn ReplayLegacyCertificates,
    ) -> Result<LegacyProgress, LegacyIssue> {
        let result = self.advance_inner(domain, memory, cancel, certificates);
        if result.is_err() {
            self.stage = Stage::Done;
        }
        result
    }
}
