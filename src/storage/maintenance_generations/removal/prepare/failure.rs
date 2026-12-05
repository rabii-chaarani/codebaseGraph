use crate::error::NativeError;
use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_generations::inventory::evidence_error::EvidenceError;
use crate::storage::maintenance_generations::preparation::failure::PreparationError;

pub(super) enum RootPreparationError {
    PayloadRemains,
    Untracked,
    Changed,
    Evidence(EvidenceError),
    Configuration(PreparationError),
    Admission(AdmissionError),
    ResourceLimit,
}

mod convert;

impl From<NativeError> for RootPreparationError {
    fn from(error: NativeError) -> Self {
        Self::Evidence(error.into())
    }
}
