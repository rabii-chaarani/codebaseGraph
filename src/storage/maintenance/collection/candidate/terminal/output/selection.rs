use crate::storage::maintenance::collection::candidate::terminal::output::context::Context;
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
mod candidate;
mod directory;
mod name;
mod scan;

pub(super) struct Search<'a, 'context> {
    context: &'a Context<'context>,
}

pub(super) fn select(
    context: &Context<'_>,
    report: &mut CandidateReport,
) -> Result<Option<[u8; 64]>, CandidateError> {
    Search { context }.scan(report)
}
