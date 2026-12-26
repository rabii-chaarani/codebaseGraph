use super::super::super::journal::next_stage;
use super::{metadata_work, CandidateError, Resume, RetirementStage, Work};

impl Resume<'_> {
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume) fn advance(
        mut self,
        next: RetirementStage,
        append: Option<[u8; 512]>,
    ) -> Result<Work, CandidateError> {
        next_stage(&mut self.leaf, next)?;
        self.slot.control.leaf = Some(self.leaf);
        metadata_work(
            self.slot.metadata,
            &self.slot.control,
            self.probe.memory,
            append,
        )
    }

    pub(in crate::storage::maintenance::collection::candidate::artifact::resume) fn stale_intent(
        mut self,
    ) -> Result<Work, CandidateError> {
        // An epoch advance without a rename may complete only the inert log.
        self.leaf.stage = RetirementStage::Done;
        self.leaf.stage_generation = 4;
        self.slot.control.leaf = Some(self.leaf);
        metadata_work(
            self.slot.metadata,
            &self.slot.control,
            self.probe.memory,
            None,
        )
    }
    pub(in crate::storage::maintenance::collection::candidate::artifact::resume) fn complete_leaf(
        self,
    ) -> Result<Work, CandidateError> {
        self.advance(RetirementStage::Done, None)
    }
}
