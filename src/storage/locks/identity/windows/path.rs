use super::file_identity;
use crate::error::NativeError;
use crate::storage::locks::identity::FileIdentity;
use std::fs::{Metadata, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;

pub(in crate::storage::locks::identity) fn path_identity(
    path: &Path,
    _: &Metadata,
) -> Result<FileIdentity, NativeError> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)?;
    file_identity(&file)
}
