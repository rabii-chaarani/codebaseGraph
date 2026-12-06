use super::super::{LockedFile, NativeError};
use crate::storage::locks::{create_new_coordination_in, set_created_file_nonce, RootedDirectory};
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::WorkspaceDirectoryIncarnation,
};

mod phase_directories;

pub(super) struct Assets {
    pub(super) origins: RootedDirectory,
    pub(super) writers: LockedFile,
    pub(super) origins_nonce: [u8; 32],
    pub(super) created_directories: Option<[WorkspaceDirectoryIncarnation; 2]>,
}

pub(super) fn create(
    root: &RootedDirectory,
    path: &Path,
    nonce: [u8; 32],
    kind: u8,
) -> Result<Assets, NativeError> {
    let writers = create_new_coordination_in(
        root,
        b".workspace-writers.lock",
        &path.join(".workspace-writers.lock"),
    )?;
    writers.initialize_creation_incarnation(nonce)?;
    let origins = root.create_directory(b".workspace-origins")?;
    let mut origins_nonce = [0; 32];
    getrandom::fill(&mut origins_nonce).map_err(|_| invalid_control_io())?;
    set_created_file_nonce(&origins.pin_handle()?, &origins_nonce)?;
    let created_directories = if kind == 1 {
        Some(phase_directories::create(root)?)
    } else {
        None
    };
    Ok(Assets {
        origins,
        writers,
        origins_nonce,
        created_directories,
    })
}
