use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use {
    crate::storage::maintenance::lifecycle::generations::error::generation_admission,
    crate::storage::maintenance::lifecycle::generations::error::generation_error,
    crate::storage::maintenance::lifecycle::generations::error::GenerationError,
};

pub(in crate::storage::maintenance::lifecycle::generations) enum PreparationError {
    DirectTarget,
    ConfigurationChanged,
    Observation(NativeError),
    Admission(AdmissionError),
    Resource,
}

impl From<PreparationError> for GenerationError {
    fn from(error: PreparationError) -> Self {
        match error {
            PreparationError::DirectTarget => Self::Unknown,
            PreparationError::ConfigurationChanged => Self::Changed,
            PreparationError::Observation(reason) => generation_error(reason),
            PreparationError::Admission(reason) => generation_admission(reason),
            PreparationError::Resource => Self::ResourceLimit,
        }
    }
}
