mod bootstrap;
mod epoch;

use super::super::Work;
use super::super::{CandidateError, CandidatePreparationState, CandidateReport};
use super::request::Request;
use super::role::Role;

pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut CandidatePreparationState,
    report: &mut CandidateReport,
) -> Result<Option<Work>, CandidateError> {
    let interest = state.legacy_interest;
    if let Some(work) = bootstrap::prepare(request, state, report)? {
        return Ok(Some(work));
    }
    let Some((domain, expected)) = epoch::for_candidate(request, interest, report)? else {
        return Ok(None);
    };
    Role {
        request: *request,
        domain: &domain,
        expected: &expected,
    }
    .prepare(state, report)
}
