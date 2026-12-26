use super::super::super::super::{prepare_artifact_candidate, CandidateReport};
use super::{CandidateError, Role, Work};
use crate::storage::maintenance::WorkCategory;

impl Role<'_> {
    pub(in crate::storage::maintenance::collection::candidate::preparation::role) fn artifact(
        &self,
        category: Option<WorkCategory>,
        report: &mut CandidateReport,
    ) -> Result<Option<Work>, CandidateError> {
        prepare_artifact_candidate(
            self.request.target,
            self.domain,
            self.expected,
            category,
            self.request.memory,
            self.request.cancel,
            report,
        )
    }
}
