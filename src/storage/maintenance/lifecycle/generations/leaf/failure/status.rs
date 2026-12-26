use {
    crate::storage::maintenance::lifecycle::generations::error::generation_admission,
    crate::storage::maintenance::lifecycle::generations::error::GenerationError,
};

use super::SelectionError;

impl From<SelectionError> for GenerationError {
    fn from(error: SelectionError) -> Self {
        match error {
            SelectionError::Active => Self::Busy,
            SelectionError::Unknown => Self::Unknown,
            SelectionError::Open(reason) => Self::Io(reason),
            SelectionError::Cancelled => Self::Cancelled,
            SelectionError::Changed => Self::Changed,
            SelectionError::Evidence(error) => error.into(),
            SelectionError::Preparation(error) => error.into(),
            SelectionError::Admission(error) => generation_admission(error),
        }
    }
}
