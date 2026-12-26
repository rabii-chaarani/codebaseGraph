use super::{MaintenanceTarget, ProjectionFailure};
use crate::storage::inventory::{real_path, same_physical_path};
use std::path::{Path, PathBuf};

pub(super) fn select<'a>(
    target: &'a MaintenanceTarget,
    storage: &'a PathBuf,
    conventional: &Path,
) -> Result<&'a PathBuf, ProjectionFailure> {
    let chosen = target.storage_root.as_ref().unwrap_or(storage);
    if chosen != storage
        && !(real_path(storage) && real_path(chosen) && same_physical_path(chosen, storage))
    {
        return Err(ProjectionFailure::InvalidObject);
    }
    require_unrelated(&target.repository_root, conventional, chosen)?;
    Ok(chosen)
}

fn require_unrelated(
    repository: &Path,
    state: &Path,
    storage: &Path,
) -> Result<(), ProjectionFailure> {
    // An ancestor of either root contains controls that belong to it.
    for protected in [repository, state] {
        if protected
            .ancestors()
            .any(|path| same_physical_path(path, storage))
        {
            return Err(ProjectionFailure::InvalidObject);
        }
    }
    Ok(())
}
