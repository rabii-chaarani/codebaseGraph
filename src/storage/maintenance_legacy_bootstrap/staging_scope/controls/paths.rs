use crate::storage::maintenance_legacy_guard::{STAGING_GATE, STAGING_OWNER, STAGING_STATE};
use std::path::{Path, PathBuf};

pub(super) fn for_root(root: &Path) -> [PathBuf; 3] {
    [STAGING_GATE, STAGING_STATE, STAGING_OWNER]
        .map(|name| root.join(std::str::from_utf8(name).unwrap()))
}
