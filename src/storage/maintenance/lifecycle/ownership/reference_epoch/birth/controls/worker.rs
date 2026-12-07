use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use super::super::super::super::invalid;

// All supported startup paths use this stable inode. Only birth creates it.
pub(super) fn initialize(destination: &RootedDirectory, worker: &Path) -> Result<(), NativeError> {
    let name = worker
        .file_name()
        .ok_or_else(|| invalid("worker_coordination_name_missing"))?
        .as_encoded_bytes();
    match destination.create_new(name) {
        Ok(file) => file.sync_all()?,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            destination.open_readonly_file(name)?;
        }
        Err(error) => return Err(error.into()),
    }
    destination.sync_namespace()?;
    Ok(())
}
