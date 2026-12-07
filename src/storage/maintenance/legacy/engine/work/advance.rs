use crate::storage::maintenance::legacy::engine::{
    Action, CandidateReport, FixedControlError, LegacyQuiescenceConfirmation, LegacyWork,
    MutationGrant,
};

mod administration;
mod confirmation;
mod enrollment;

impl LegacyWork {
    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<CandidateReport, FixedControlError> {
        let pending = match &mut self.action {
            Action::Native(work) => return work.advance(grant, confirmation),
            Action::Pending => return Ok(self.report),
            Action::Staging(work) => {
                work.advance(&self.memory, grant)?;
                true
            }
            Action::Enrollment(prepared) => {
                enrollment::run(prepared, confirmation, grant, &self.memory)?;
                true
            }
            Action::Administration(prepared) => {
                administration::run(prepared, confirmation, grant, &self.memory)?
            }
        };
        self.report.pending = pending;
        self.report.mutated_entries = 1;
        Ok(self.report)
    }
}
