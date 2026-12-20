use crate::{
    error::NativeError,
    storage::maintenance::lifecycle::{
        admission::AdmissionError,
        generations::error::{generation_admission, generation_error, GenerationError},
    },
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
