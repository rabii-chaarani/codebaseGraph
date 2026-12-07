use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;
use crate::storage::maintenance::lifecycle::generations::preparation::failure::PreparationError;
use {
    crate::storage::maintenance::lifecycle::generations::error::generation_admission,
    crate::storage::maintenance::lifecycle::generations::error::GenerationError,
};

use super::RootPreparationError;

impl From<EvidenceError> for RootPreparationError {
    fn from(error: EvidenceError) -> Self {
        Self::Evidence(error)
    }
}
impl From<PreparationError> for RootPreparationError {
    fn from(error: PreparationError) -> Self {
        Self::Configuration(error)
    }
}
impl From<RootPreparationError> for GenerationError {
    fn from(error: RootPreparationError) -> Self {
        match error {
            RootPreparationError::PayloadRemains => Self::Busy,
            RootPreparationError::Untracked => Self::Unknown,
            RootPreparationError::Changed => Self::Changed,
            RootPreparationError::Evidence(error) => error.into(),
            RootPreparationError::Configuration(error) => error.into(),
            RootPreparationError::Admission(error) => generation_admission(error),
            RootPreparationError::ResourceLimit => Self::ResourceLimit,
        }
    }
}
