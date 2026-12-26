use std::io::ErrorKind;

use crate::error::NativeError;
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};

pub(crate) fn observe_native_lock(
    directory: &RootedDirectory,
) -> Result<Option<FileIdentity>, NativeError> {
    match directory.open_readonly_file(b"graph.ldb.lock") {
        Ok(file) => Ok(Some(file_identity(&file)?)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}
