use super::{application::Application, dispatch};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::legacy::generations_engine::{invalid, LegacyNativeWork};

impl LegacyNativeWork {
    #[inline(never)]
    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        _confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<CandidateReport, FixedControlError> {
        let mut application = Application {
            job: self.job.as_mut().ok_or_else(invalid)?,
            grant,
            memory: &self.memory,
            committed: &mut self.committed,
            report: &mut self.report,
            done: &mut self.done,
        };
        dispatch::advance(&mut application, &mut self.action)?;
        Ok(self.report)
    }
}
