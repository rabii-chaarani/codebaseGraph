mod advance;
mod reset;

use super::super::super::{CandidateError, Work};
use super::super::journal::metadata_work;
use super::state::Resume;
use crate::storage::maintenance::collection::journal::RetirementStage;

impl Resume<'_> {
    pub(super) fn inert(self) -> Result<Option<Work>, CandidateError> {
        let probe = self.probe;
        let work = match self.leaf.stage {
            RetirementStage::AppendIntent => {
                let frame = self.leaf.encode();
                self.advance(RetirementStage::FrameReady, Some(frame))?
            }
            RetirementStage::Done => self.advance(RetirementStage::ResetIntent, None)?,
            RetirementStage::ResetIntent => self.reset()?,
            _ => unreachable!(),
        };
        probe.check_cancel(work)
    }
}
