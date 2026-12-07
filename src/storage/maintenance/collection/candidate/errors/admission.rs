use super::{evidence::io, CandidateError};
use crate::storage::locks::FixedControlError;

pub(in crate::storage::maintenance::collection::candidate) fn admission(
    error: FixedControlError,
) -> CandidateError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup admission rejected: {error:?}");
    }
    match error {
        FixedControlError::Io(error) => io(error),
        FixedControlError::Resource(_) => CandidateError::ResourceLimit,
        _ => CandidateError::Stale,
    }
}
