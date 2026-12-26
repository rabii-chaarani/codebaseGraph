use super::super::super::MemoryBox;
use super::super::slot::ArtifactSlot;
use super::{CandidateError, CandidateReport, Probe, Work, WorkCategory};
use crate::storage::maintenance::lifecycle::admission::{
    PreparedCanonical, PreparedPrivateMetadata,
};

impl Probe<'_> {
    #[inline(never)]
    pub(super) fn route(
        &self,
        ready: MemoryBox<PreparedCanonical>,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        category: Option<WorkCategory>,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let slot = ArtifactSlot::open(self, ready.origin_scope(), metadata)?;
        if let Some(leaf) = slot.control.leaf {
            self.resume(slot, ready, leaf, report)
        } else {
            drop(ready);
            self.select(slot, category, report)
        }
    }
}
