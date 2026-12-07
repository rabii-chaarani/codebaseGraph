use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generation_gate::files::generation::open_generation;
use crate::storage::maintenance::lifecycle::generations::admission_fault::admission_invalid;

pub(super) fn open(
    root: &RootedDirectory,
    generation: (&[u8; 128], u8),
    id: FileIdentity,
) -> Result<Option<RootedDirectory>, AdmissionError> {
    match open_generation(root, generation.0, generation.1) {
        Ok(directory) if directory.identity() == id => Ok(Some(directory)),
        Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err(admission_invalid()),
    }
}

pub(super) fn missing(
    root: &RootedDirectory,
    generation: (&[u8; 128], u8),
) -> Result<bool, NativeError> {
    match open_generation(root, generation.0, generation.1) {
        Ok(_) => Ok(false),
        Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error),
    }
}
