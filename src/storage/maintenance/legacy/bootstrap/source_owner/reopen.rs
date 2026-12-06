mod build;
mod open;
mod read;

use super::super::{LegacyClosedVersion, LegacySourceOwner};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::path::{Path, PathBuf};

/// Reacquires the dedicated lease before reconstructing an owner from a closed version.
pub(super) fn owner(
    root_path: &Path,
    paths: &[PathBuf; 3],
    expected: &LegacyClosedVersion,
    staging: bool,
    memory: &CleanupMemory,
) -> Result<LegacySourceOwner, FixedControlError> {
    let floor = memory
        .reserve(
            std::mem::size_of::<LegacySourceOwner>()
                + 24576
                + root_path.as_os_str().as_encoded_bytes().len() * 4,
        )
        .map_err(FixedControlError::Resource)?;
    let opened = open::owner(root_path, paths, expected.root_identity(), memory)?;
    let observed = read::observation(&opened, &paths[2], memory)?;
    build::owner(opened, observed, paths, expected, staging, floor)
}
