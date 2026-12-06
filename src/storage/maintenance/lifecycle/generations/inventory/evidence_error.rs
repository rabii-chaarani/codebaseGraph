use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::generations::error::GenerationError;
use std::io::ErrorKind;

pub(in crate::storage::maintenance::lifecycle::generations) enum EvidenceError {
    Io(ErrorKind),
    Unknown,
    Changed,
}

impl From<NativeError> for EvidenceError {
    fn from(error: NativeError) -> Self {
        match error {
            NativeError::Io(error) => Self::Io(error.kind()),
            _ => Self::Unknown,
        }
    }
}

impl From<EvidenceError> for GenerationError {
    fn from(error: EvidenceError) -> Self {
        match error {
            EvidenceError::Io(kind) => Self::Io(kind),
            EvidenceError::Unknown => Self::Unknown,
            EvidenceError::Changed => Self::Changed,
        }
    }
}
