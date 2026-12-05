use crate::error::NativeError;
#[cfg(test)]
use crate::storage::direct::faults;
use crate::storage::direct::filesystem::{
    durability::sync_parent, ensure_not_symlink, remove_if_safe,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn stash_destination(to: &Path) -> Result<(), NativeError> {
    let shadow = shadow_path(to);
    if shadow.exists() {
        remove_if_safe(&shadow)?;
    }
    if to.exists() {
        ensure_not_symlink(to)?;
        fs::rename(to, &shadow)?;
        #[cfg(test)]
        faults::check(&faults::Point::AfterShadowRename(to.to_path_buf()))?;
        sync_parent(&shadow)?;
    }
    Ok(())
}

pub(in crate::storage::direct) fn shadow_path(path: &Path) -> PathBuf {
    PathBuf::from(format!("{}.shadow", path.display()))
}
