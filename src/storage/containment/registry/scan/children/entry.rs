use crate::storage::containment::registry::{
    entries::present, scan::probe_registry_mode, LifecycleProbe,
};
use std::fs::DirEntry;

pub(super) fn probe_entry(entry: &DirEntry, mode: LifecycleProbe) -> Result<bool, String> {
    let Some(kind) = present(entry.file_type())? else {
        return Ok(true);
    };
    if kind.is_symlink() {
        return Ok(false);
    }
    if kind.is_dir() {
        return probe_registry_mode(&entry.path(), mode);
    }
    Ok(true)
}
