use crate::error::NativeError;
use crate::storage::maintenance_budget::ResourceLimit;
use crate::storage::maintenance_generations::preparation::failure::PreparationError;
use crate::storage::maintenance_generations::proof::failure::InvalidProof;

use super::SelectionError;

impl From<NativeError> for SelectionError {
    fn from(error: NativeError) -> Self {
        Self::Evidence(error.into())
    }
}
impl From<ResourceLimit> for SelectionError {
    fn from(_: ResourceLimit) -> Self {
        Self::Preparation(PreparationError::Resource)
    }
}

impl From<InvalidProof> for SelectionError {
    fn from(error: InvalidProof) -> Self {
        match error {
            InvalidProof::Unknown => Self::Unknown,
            InvalidProof::MismatchedReceipts => Self::Changed,
        }
    }
}

impl From<PreparationError> for SelectionError {
    fn from(error: PreparationError) -> Self {
        Self::Preparation(error)
    }
}
