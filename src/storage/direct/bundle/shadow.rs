mod prior;
pub(in crate::storage::direct) use prior::shadow_path;

use crate::error::NativeError;
#[cfg(test)]
use crate::storage::direct::faults;
use crate::storage::direct::filesystem::{durability::sync_parent, ensure_regular_file};
use std::{fs, path::Path};

pub(in crate::storage::direct) fn replace_with_shadow(
    from: &Path,
    to: &Path,
) -> Result<(), NativeError> {
    if !from.exists() {
        // Replay may reach a member whose candidate was already promoted.
        return to.exists().then_some(()).ok_or_else(|| {
            NativeError::InvalidInput(format!("publish source does not exist: {}", from.display()))
        });
    }
    ensure_regular_file(from)?;
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    prior::stash_destination(to)?;
    fs::rename(from, to)?;
    #[cfg(test)]
    faults::check(&faults::Point::AfterCandidateRename(to.to_path_buf()))?;
    sync_parent(to)?;
    Ok(())
}
