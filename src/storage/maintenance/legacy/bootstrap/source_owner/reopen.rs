mod build;
mod open;
mod read;

use super::super::{LegacyClosedVersion, LegacySourceOwner};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::{
    locks::FixedControlError as Error,
    maintenance::{legacy::guard::invalid, lifecycle::admission},
};
use std::path;

/// Reacquires the dedicated lease before reconstructing an owner from a closed version.
pub(super) fn owner(
    binding: &mut admission::PreparedTargetBinding,
    root_path: &path::Path,
    paths: &[path::PathBuf; 3],
    expected: &LegacyClosedVersion,
    staging: bool,
    memory: &CleanupMemory,
) -> Result<LegacySourceOwner, Error> {
    if !binding.is_current()? {
        return Err(invalid(crate::storage::locks::FixedControlProblem::Changed));
    }
    let floor = crate::storage::maintenance::legacy::budget::owner(root_path, memory)?;
    let opened = open::owner(root_path, paths, expected.root_identity(), memory)?;
    let observed = read::observation(&opened, &paths[2], memory)?;
    build::owner(opened, observed, paths, expected, staging, floor)
}
