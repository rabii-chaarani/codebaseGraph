use super::super::super::addresses::STAGING_GATE;
use crate::error::NativeError;
use std::io::ErrorKind;
use std::path::Path;
use {
    crate::storage::locks::create_new_coordination_in,
    crate::storage::locks::open_existing_shared_coordination, crate::storage::locks::LockedFile,
    crate::storage::locks::RootedDirectory,
};

pub(super) fn share(root: &RootedDirectory, state_path: &Path) -> Result<LockedFile, NativeError> {
    let path = state_path.join(std::str::from_utf8(STAGING_GATE).unwrap());
    match open_existing_shared_coordination(&path) {
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::NotFound => create(root, &path),
        result => result,
    }
}

fn create(root: &RootedDirectory, path: &Path) -> Result<LockedFile, NativeError> {
    match create_new_coordination_in(root, STAGING_GATE, path) {
        Ok(gate) => {
            let mut nonce = [0; 32];
            getrandom::fill(&mut nonce).map_err(|_| {
                NativeError::InvalidInput("legacy staging nonce unavailable".into())
            })?;
            gate.initialize_creation_incarnation(nonce)?;
            gate.share_after_creation()
        }
        Err(NativeError::Io(error)) if error.kind() == ErrorKind::AlreadyExists => {
            open_existing_shared_coordination(path)
        }
        Err(error) => Err(error),
    }
}
