use crate::error::NativeError;
use crate::storage::locks::{file_identity, LockedFile, RootedDirectory};

use super::super::super::invalid;

pub(super) fn initialize(
    root: &RootedDirectory,
    lock: &LockedFile,
    incarnation: [u8; 32],
) -> Result<(), NativeError> {
    let named = root.open_existing(b".use.lock")?;
    if file_identity(&named)? != lock.identity()? {
        return Err(invalid("artifact_coordination_incarnation_changed"));
    }
    drop(named);
    lock.initialize_creation_incarnation(incarnation)
}
