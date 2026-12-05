use crate::error::NativeError;
use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_generations::error::{
    generation_admission, generation_error, GenerationError,
};

pub(in crate::storage::maintenance_generations) enum PreparationError {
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
