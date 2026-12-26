use std::io::ErrorKind;
use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{try_open_existing_shared_coordination, FileIdentity, LockedFile};

use super::directory_identity;

pub(super) fn directory(path: &Path) -> Result<Option<FileIdentity>, NativeError> {
    missing_is_absent(directory_identity(path).map(Some))
}

pub(super) fn shared(root: &Path) -> Result<Option<LockedFile>, NativeError> {
    missing_is_absent(try_open_existing_shared_coordination(
        &root.join(".use.lock"),
    ))
}

fn missing_is_absent<T>(result: Result<Option<T>, NativeError>) -> Result<Option<T>, NativeError> {
    match result {
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => Ok(None),
        result => result,
    }
}
