use super::super::super::deferred;
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};

pub(super) fn reject(
    error: FixedControlError,
    report: &mut CandidateReport,
) -> Result<(), CandidateError> {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup scheduling mutation rejected: {error:?}");
    }
    match error {
        FixedControlError::Resource(_) => return Err(CandidateError::ResourceLimit),
        FixedControlError::Io(_) => deferred(report, 12),
        FixedControlError::Grant(_) | FixedControlError::Invalid(FixedControlProblem::Busy) => {
            deferred(report, 2)
        }
        _ => deferred(report, 5),
    }
    Ok(())
}
