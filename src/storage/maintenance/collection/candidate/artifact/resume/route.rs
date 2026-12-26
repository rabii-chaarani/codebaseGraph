use super::super::super::{CandidateError, CandidateReport, MemoryBox, Work};
use super::super::slot::{ArtifactSlot, Probe};
use super::state::Resume;
use crate::storage::maintenance::collection::journal::RetirementStage;
use crate::storage::maintenance::{
    collection::journal::RetirementLeaf, lifecycle::admission::PreparedCanonical,
};

impl Probe<'_> {
    #[inline(never)]
    pub(in crate::storage::maintenance::collection::candidate::artifact) fn resume(
        &self,
        slot: ArtifactSlot,
        ready: MemoryBox<PreparedCanonical>,
        leaf: RetirementLeaf,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        report.pending = true;
        report.reasons |= 1 << 7;
        let resumed = Resume {
            probe: self,
            slot,
            ready,
            leaf,
        };
        match leaf.stage {
            RetirementStage::AppendIntent
            | RetirementStage::Done
            | RetirementStage::ResetIntent => resumed.inert(),
            RetirementStage::FrameReady
            | RetirementStage::Detached
            | RetirementStage::PayloadGone => resumed.active(report),
        }
    }
}
