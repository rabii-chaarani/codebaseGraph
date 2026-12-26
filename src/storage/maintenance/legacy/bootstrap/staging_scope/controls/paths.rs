use std::path::{Path, PathBuf};
use {
    crate::storage::maintenance::legacy::guard::STAGING_GATE,
    crate::storage::maintenance::legacy::guard::STAGING_OWNER,
    crate::storage::maintenance::legacy::guard::STAGING_STATE,
};

pub(super) fn for_root(root: &Path) -> [PathBuf; 3] {
    [STAGING_GATE, STAGING_STATE, STAGING_OWNER]
        .map(|name| root.join(std::str::from_utf8(name).unwrap()))
}
