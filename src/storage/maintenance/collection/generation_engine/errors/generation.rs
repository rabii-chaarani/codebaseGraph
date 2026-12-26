use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::ResourceLimit;
use crate::storage::maintenance::lifecycle::generations::error::GenerationError;

pub(in crate::storage::maintenance::collection::generation_engine) fn generation_error(
    error: GenerationError,
) -> FixedControlError {
    match error {
        GenerationError::Io(kind) => std::io::Error::from(kind).into(),
        GenerationError::ResourceLimit => {
            FixedControlError::Resource(ResourceLimit::CeilingExceeded)
        }
        GenerationError::Busy => FixedControlError::Invalid(FixedControlProblem::Busy),
        _ => FixedControlError::Invalid(FixedControlProblem::Changed),
    }
}
