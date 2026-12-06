use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;

use super::work::action::Action;
use super::work::GenerationWork;

mod leaf;
mod metadata;
mod root;

impl GenerationWork {
    pub(crate) fn requires_legacy_confirmation(&self) -> bool {
        false
    }

    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        _confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<CandidateReport, FixedControlError> {
        let mut report = self.report;
        match &mut self.action {
            Action::Metadata(action) => action.advance(grant, &mut report)?,
            Action::Leaf(action) => action.advance(grant, &mut report)?,
            Action::Root(action) => action.advance(grant, &mut report)?,
        }
        Ok(report)
    }
}
