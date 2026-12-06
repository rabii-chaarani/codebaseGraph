use super::PinnedDirectories;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{open_fixed_control, FixedControlError, FixedControlKind as Kind};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::source_observation::source_observation_scratch_boxed;
use std::path::Path;

pub(super) fn open<'a>(
    target: &'a MaintenanceTarget,
    staging_root: &'a Path,
    memory: &CleanupMemory,
) -> Result<PinnedDirectories<'a>, FixedControlError> {
    let mut scratch = source_observation_scratch_boxed(memory)?;
    let root = open_fixed_control(&target.state_root, Kind::Directory, false, &mut scratch)?;
    let staging = open_fixed_control(staging_root, Kind::Directory, false, &mut scratch)?;
    let repository = open_fixed_control(
        &target.repository_root,
        Kind::Directory,
        false,
        &mut scratch,
    )?;
    Ok(PinnedDirectories {
        repository,
        staging,
        root,
        scratch,
        root_path: &target.state_root,
        staging_path: staging_root,
    })
}
