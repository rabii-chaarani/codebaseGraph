mod validation;

use super::{NativeError, OpenPolicy, Path};
use crate::storage::locks::{path_identity, FileIdentity};
use std::fs;

pub(in crate::storage::locks::lease::open) struct ParentSnapshot<'a> {
    path: &'a Path,
    identity: FileIdentity,
}

pub(in crate::storage::locks::lease::open) fn snapshot_parent(
    path: &Path,
    policy: OpenPolicy,
) -> Result<ParentSnapshot<'_>, NativeError> {
    if let Some(parent) = path.parent() {
        if matches!(policy, OpenPolicy::CreateParents) {
            fs::create_dir_all(parent)?;
        }
        let parent_metadata = fs::symlink_metadata(parent)?;
        if parent_metadata.file_type().is_symlink() || !parent_metadata.is_dir() {
            return Err(NativeError::InvalidInput(format!(
                "lock parent must be a real directory: {}",
                parent.display()
            )));
        }
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    Ok(ParentSnapshot {
        path: parent,
        identity: path_identity(parent)?,
    })
}
