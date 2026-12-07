use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::ResourceLimit;
use crate::storage::maintenance::collection::candidate::CandidateError;

pub(in crate::storage::maintenance::collection::generation_engine) fn candidate_error(
    error: CandidateError,
) -> FixedControlError {
    match error {
        CandidateError::Io(kind) => std::io::Error::from(kind).into(),
        CandidateError::ResourceLimit => {
            FixedControlError::Resource(ResourceLimit::CeilingExceeded)
        }
        _ => FixedControlError::Invalid(FixedControlProblem::Changed),
    }
}
