use super::super::super::{admission, deferred};
use super::{CandidateError, CandidatePreparationState, CandidateReport, Request, Work};
use crate::storage::maintenance::legacy::engine::prepare_bootstrap_work;

pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut CandidatePreparationState,
    report: &mut CandidateReport,
) -> Result<Option<Work>, CandidateError> {
    let work = prepare_bootstrap_work(
        request.target,
        request.binding,
        &mut state.legacy_jobs,
        request.memory,
        request.cancel,
        state.legacy_interest,
    )
    .map_err(admission)?;
    if work.is_none() && state.legacy_jobs.needs_operator() {
        deferred(report, 3);
    }
    Ok(work.map(Work::Legacy))
}
