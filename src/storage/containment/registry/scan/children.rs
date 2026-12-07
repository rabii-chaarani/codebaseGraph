mod entry;

use super::LifecycleProbe;
use crate::storage::containment::registry::entries::present;
use std::{fs, path::Path};

pub(super) fn probe_children(root: &Path, mode: LifecycleProbe) -> Result<bool, String> {
    for entry in fs::read_dir(root).map_err(|error| error.to_string())? {
        if let Some(entry) = present(entry)? {
            if !entry::probe_entry(&entry, mode)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}
