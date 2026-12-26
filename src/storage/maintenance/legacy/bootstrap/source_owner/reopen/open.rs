mod leases;

use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlScratch, FixedLockedFile, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::fs::File;
use std::path::{Path, PathBuf};

pub(super) struct OpenOwner {
    pub(super) state: File,
    pub(super) owner: FixedLockedFile,
    pub(super) gate: FixedLockedFile,
    pub(super) root: RootedDirectory,
    _scratch: FixedControlScratch,
}

pub(super) fn owner(
    root: &Path,
    paths: &[PathBuf; 3],
    expected_root: FileIdentity,
    memory: &CleanupMemory,
) -> Result<OpenOwner, FixedControlError> {
    let mut scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(FixedControlError::Resource)?,
    )?;
    let root = RootedDirectory::open_fixed(root, expected_root, false, &mut scratch)?;
    let (gate, owner, state) =
        leases::acquire(paths.each_ref().map(PathBuf::as_path), &mut scratch)?;
    Ok(OpenOwner {
        state,
        owner,
        gate,
        root,
        _scratch: scratch,
    })
}
