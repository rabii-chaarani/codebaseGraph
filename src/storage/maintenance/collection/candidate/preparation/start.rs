use super::{direct, request, resources, CandidatePreparationState};

use super::super::{
    CandidateError, CandidateReport, CleanupMemory, MaintenanceTarget, PreparedCandidate,
    PreparedTargetBinding,
};

pub(crate) fn prepare_candidate_with_state(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    state: &mut CandidatePreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
) -> Result<Option<PreparedCandidate>, CandidateError> {
    state.bind(binding.digest());
    state
        .legacy_jobs
        .set_request_metadata(state.legacy_metadata);
    *report = CandidateReport::default();
    if cancel() {
        state.clear();
        return Err(CandidateError::Cancelled);
    }
    let request = request::Request {
        target,
        binding,
        memory,
        cancel,
    };
    let ready = resources::Ready::reserve(&request)?;
    let Some(work) = direct::prepare(&request, state, report)? else {
        return Ok(None);
    };
    ready.package(work, *report, memory).map(Some)
}
