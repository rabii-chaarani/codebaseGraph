use crate::storage::containment::registry::ensure_registry_empty;
use std::fs;

pub(super) fn collect_phase(entry: fs::DirEntry) -> Result<bool, String> {
    if !entry
        .file_name()
        .to_str()
        .is_some_and(|name| name.starts_with("phase-"))
    {
        return Ok(false);
    }
    let kind = entry.file_type().map_err(|error| error.to_string())?;
    if kind.is_symlink() {
        return Err("containment_unknown: refusing symlinked phase workspace".into());
    }
    if !kind.is_dir() {
        return Ok(false);
    }

    // Recheck the confined direct child after the all-registry gate.
    let path = entry.path();
    ensure_registry_empty(&path)?;
    fs::remove_dir_all(path).map_err(|error| error.to_string())?;
    Ok(true)
}
