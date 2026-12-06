use std::io;
use {
    crate::storage::maintenance::lifecycle::generations::error::generation_admission,
    crate::storage::maintenance::lifecycle::generations::error::generation_error,
    crate::storage::maintenance::lifecycle::generations::error::GenerationError,
};

use super::WalkError;

impl From<io::Error> for WalkError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

impl From<WalkError> for GenerationError {
    fn from(error: WalkError) -> Self {
        match error {
            WalkError::Io(kind) => Self::Io(kind),
            WalkError::Cancelled => Self::Cancelled,
            WalkError::DispositionChanged => Self::Changed,
            WalkError::Admission(reason) => generation_admission(reason),
            WalkError::Untracked => Self::Unknown,
            WalkError::Emit(reason) => reason.into(),
            WalkError::Observation(reason) => generation_error(reason),
        }
    }
}
