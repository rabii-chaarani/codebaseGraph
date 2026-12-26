mod children;

use crate::storage::containment::{
    lifecycle::{probe_lifecycle_mode, LifecycleProbe},
    paths::anchor,
};
use std::{fs, path::Path};

pub(super) fn probe_registry_mode(root: &Path, mode: LifecycleProbe) -> Result<bool, String> {
    let root = anchor(root)?;
    let metadata = match fs::symlink_metadata(&root) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error.to_string()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Ok(false);
    }
    if root
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(".lifecycle-"))
    {
        return probe_lifecycle_mode(&root, mode);
    }
    children::probe_children(&root, mode)
}
