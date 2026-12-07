mod leaf;

use super::super::{metadata, workspace};
use super::Work;
use crate::storage::locks::FixedControlError;
use crate::storage::locks::FixedControlProblem;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;

pub(super) fn apply(
    selected: &mut Work,
    grant: &mut MutationGrant,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    report: &mut CandidateReport,
    needs_disposal: &mut bool,
) -> Result<Result<(), FixedControlError>, CandidateError> {
    let result = match selected {
        Work::Scheduled { .. } => Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        )),
        Work::Legacy(work) => work
            .advance(grant, confirmation)
            .map(|actual| *report = actual),
        Work::Generation(work) => work
            .advance(grant, confirmation)
            .map(|actual| *report = actual),
        Work::Backup(work) => work
            .advance(grant, confirmation)
            .map(|actual| *report = actual),
        Work::Terminal(work) => work.advance(grant, report),
        Work::WorkspaceRoot { terminal, removal } => {
            workspace::advance(terminal, removal, grant, report)?
        }
        work @ Work::Metadata { .. } => metadata::apply(work, grant),
        work @ Work::Leaf { .. } => leaf::apply(work, grant, report, needs_disposal),
    };
    Ok(result)
}
