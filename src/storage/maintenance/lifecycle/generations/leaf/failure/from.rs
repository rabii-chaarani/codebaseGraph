use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;
use crate::storage::maintenance::lifecycle::generations::inventory::payload_error::PayloadError;

use super::SelectionError;

impl From<EvidenceError> for SelectionError {
    fn from(error: EvidenceError) -> Self {
        Self::Evidence(error)
    }
}
impl From<PayloadError> for SelectionError {
    fn from(error: PayloadError) -> Self {
        match error {
            PayloadError::Open(error) => Self::Open(error),
            PayloadError::Read(error) => error.into(),
            PayloadError::MissingBinding => Self::Unknown,
            PayloadError::Cancelled => Self::Cancelled,
            PayloadError::Resource(error) => error.into(),
            PayloadError::StampMismatch => Self::Changed,
        }
    }
}
