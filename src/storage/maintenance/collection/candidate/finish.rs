mod held;
mod reconcile;

use super::{
    CandidateAdvance, CandidateError, CandidatePreparationState, CandidateReport,
    PreparedCandidate, Work,
};

pub(crate) fn finish_candidate(
    prepared: &mut PreparedCandidate,
    advance: CandidateAdvance,
    state: &mut CandidatePreparationState,
    cancel: &dyn Fn() -> bool,
) -> Result<CandidateReport, CandidateError> {
    if cancel() {
        return Err(CandidateError::Cancelled);
    }
    let selected = match &mut **prepared.work.get_mut() {
        Work::Scheduled { inner, .. } => &mut **inner,
        other => other,
    };
    reconcile::finish(selected, state)?;
    held::release(selected);
    Ok(advance.report)
}
