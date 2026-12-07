use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::NativeError;
use crate::storage::locks::FileIdentity;

use super::super::super::{absolute, directory_identity, invalid};

pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) struct CreatedRoot {
    pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) path: PathBuf,
    pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) identity: FileIdentity,
    pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) created: bool,
}

pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) fn create(
    path: &Path,
) -> Result<CreatedRoot, NativeError> {
    let path = absolute(path)?;
    fs::create_dir_all(
        path.parent()
            .ok_or_else(|| invalid("artifact_parent_missing"))?,
    )?;
    let created = match fs::create_dir(&path) {
        Ok(()) => true,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => false,
        Err(error) => return Err(error.into()),
    };
    let identity = directory_identity(&path)?;
    Ok(CreatedRoot {
        path,
        identity,
        created,
    })
}
