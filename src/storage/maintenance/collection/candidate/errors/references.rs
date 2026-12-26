use super::CandidateError;

pub(in crate::storage::maintenance::collection::candidate) fn reference(
    error: crate::storage::maintenance::collection::references::ReferenceIssue,
) -> CandidateError {
    use crate::storage::maintenance::collection::references::ReferenceIssue as R;
    match error {
        R::ResourceLimit(_) => CandidateError::ResourceLimit,
        R::Io(k) => CandidateError::Io(k),
        R::Stale => CandidateError::Stale,
        R::Cancelled => CandidateError::Cancelled,
        R::Unknown => CandidateError::InvalidEvidence,
    }
}
