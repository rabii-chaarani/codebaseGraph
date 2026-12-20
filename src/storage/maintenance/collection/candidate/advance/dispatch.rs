mod leaf;
#[cfg(test)]
mod trace;

use super::super::Work;
use super::{metadata, workspace};
use crate::storage::{
    locks::{FixedControlError, FixedControlProblem},
    maintenance::collection::{
        budget::MutationGrant,
        candidate::{CandidateError, CandidateReport},
        scheduler::LegacyQuiescenceConfirmation,
    },
};

pub(super) fn apply(
    selected: &mut Work,
    grant: &mut MutationGrant,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    report: &mut CandidateReport,
    needs_disposal: &mut bool,
) -> Result<Result<(), FixedControlError>, CandidateError> {
    #[cfg(test)]
    let operation = trace::operation(selected);
    let replace = |actual| *report = actual;
    let result = match selected {
        Work::Scheduled { .. } => Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        )),
        Work::Legacy(work) => work.advance(grant, confirmation).map(replace),
        Work::Generation(work) => work.advance(grant, confirmation).map(replace),
        Work::Backup(work) => work.advance(grant, confirmation).map(replace),
        Work::Terminal(work) => work.advance(grant, report),
        Work::WorkspaceRoot { terminal, removal } => {
            workspace::advance(terminal, removal, grant, report)?
        }
        work @ Work::Metadata { .. } => metadata::apply(work, grant),
        work @ Work::Leaf { .. } => leaf::apply(work, grant, report, needs_disposal),
    };
    #[cfg(test)]
    trace::report(operation, &result);
    Ok(result)
}
