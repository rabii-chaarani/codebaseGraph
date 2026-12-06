use super::super::super::{invalid_control_io, SELECTOR_NAME};
use super::NativeError;
use crate::storage::locks::{
    file_identity, FileIdentity, FixedControlError, FixedLockedFile, LockMode, RootedDirectory,
};

pub(super) fn try_lock(
    directory: &RootedDirectory,
    expected: FileIdentity,
) -> Result<Option<FixedLockedFile>, NativeError> {
    let selector = directory.open_existing(SELECTOR_NAME)?;
    if file_identity(&selector)? != expected {
        return Ok(None);
    }
    FixedLockedFile::try_lock(selector, LockMode::Exclusive).map_err(|error| match error {
        FixedControlError::Io(error) => NativeError::Io(error),
        _ => NativeError::Io(invalid_control_io()),
    })
}
