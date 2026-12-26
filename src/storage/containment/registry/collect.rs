mod phase;

use super::{ensure_registry_empty, entries::present};
use crate::storage::containment::paths::anchor;
use std::{fs, path::Path};

/// Call while holding the destination's exclusive storage writer lease.
pub(crate) fn collect_registry(root: &Path) -> Result<(), String> {
    let root = anchor(root)?;
    ensure_registry_empty(&root)?;
    let Some(entries) = present(fs::read_dir(&root))? else {
        return Ok(());
    };
    let mut collected = 0;
    for entry in entries {
        if phase::collect_phase(entry.map_err(|error| error.to_string())?)? {
            collected += 1;
            if collected >= 128 {
                break;
            }
        }
    }
    Ok(())
}
