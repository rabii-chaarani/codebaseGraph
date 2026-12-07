use super::Active;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport, Work};
use crate::storage::maintenance::collection::journal::RetirementStage;

impl Active<'_> {
    pub(super) fn dispatch(
        self,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        let probe = self.resumed.probe;
        let work = match self.resumed.leaf.stage {
            RetirementStage::FrameReady => self.detach(report)?,
            RetirementStage::Detached => self.unlink(report)?,
            RetirementStage::PayloadGone => self.receipt(report)?,
            _ => unreachable!(),
        };
        match work {
            Some(work) => probe.check_cancel(work),
            None => Ok(None),
        }
    }
}
