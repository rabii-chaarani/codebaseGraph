use super::FileIdentity;
use crate::error::NativeError;
use std::fs::{File, Metadata};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub(super) fn path_identity(_: &Path, metadata: &Metadata) -> Result<FileIdentity, NativeError> {
    Ok(metadata_identity(metadata))
}

pub(crate) fn file_identity(file: &File) -> Result<FileIdentity, NativeError> {
    Ok(metadata_identity(&file.metadata()?))
}

pub(crate) fn file_link_count(file: &File) -> Result<u64, NativeError> {
    Ok(file.metadata()?.nlink())
}

fn metadata_identity(metadata: &Metadata) -> FileIdentity {
    FileIdentity::from_fixed_words(metadata.dev(), metadata.ino())
}
pub(super) const DIRECTORY_NOT_EMPTY: Option<i32> = Some(libc::ENOTEMPTY);
