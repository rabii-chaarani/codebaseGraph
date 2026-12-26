use crate::storage::locks::{open_fixed_control, FixedControlKind};
use crate::storage::maintenance::collection::backup::{
    BackupIssue, CleanupMemory, MaintenanceTarget,
};
use std::fs::File;
use std::path::PathBuf;

mod budget;
mod managed;

/// Open only the selected source after observing the caller's target binding.
/// The returned database and manifest are the only retained source handles.
pub(crate) fn open_current_source(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<(File, File), BackupIssue> {
    let _paths = budget::paths(target, memory)?;
    let mut scratch = budget::scratch(memory)?;
    let (database, manifest) = paths(target)?;
    let database = open_fixed_control(&database, FixedControlKind::File, false, &mut scratch)
        .map_err(|_| BackupIssue::Changed)?;
    let manifest = open_fixed_control(&manifest, FixedControlKind::File, false, &mut scratch)
        .map_err(|_| BackupIssue::Changed)?;
    Ok((database, manifest))
}

fn paths(target: &MaintenanceTarget) -> Result<(PathBuf, PathBuf), BackupIssue> {
    if let Some(pair) = &target.direct_pair {
        return Ok((pair.database.clone(), pair.manifest.clone()));
    }
    managed::paths(target.storage_root.as_deref().ok_or(BackupIssue::Unknown)?)
}
