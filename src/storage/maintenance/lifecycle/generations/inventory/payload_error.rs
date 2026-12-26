use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::maintenance::collection::budget::ResourceLimit;

pub(in crate::storage::maintenance::lifecycle::generations) enum PayloadError {
    Open(ErrorKind),
    Read(NativeError),
    MissingBinding,
    Cancelled,
    Resource(ResourceLimit),
    StampMismatch,
}

impl From<NativeError> for PayloadError {
    fn from(error: NativeError) -> Self {
        Self::Read(error)
    }
}
