use crate::storage::maintenance::lifecycle::generations::discovery::feed::CandidateFailure;
use crate::storage::maintenance::lifecycle::generations::discovery::scan::failure::WalkError;
use crate::storage::maintenance::lifecycle::generations::discovery::scan::walk::counts::Counts;

pub(super) fn record(
    report: &mut Counts,
    observation: Result<(), CandidateFailure>,
) -> Option<WalkError> {
    match observation {
        Ok(()) => None,
        Err(CandidateFailure::Stop(error)) => Some(WalkError::Emit(error)),
        Err(CandidateFailure::Unavailable) => {
            report.unknown();
            None
        }
    }
}
