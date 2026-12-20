use super::FileIdentity;
use crate::error::NativeError;
use std::{
    fs::{File, Metadata},
    path::Path,
};

pub(super) fn path_identity(_: &Path, _: &Metadata) -> Result<FileIdentity, NativeError> {
    Err(NativeError::InvalidInput(
        "physical_identity_unavailable".into(),
    ))
}

pub(crate) fn file_identity(_: &File) -> Result<FileIdentity, NativeError> {
    Err(NativeError::InvalidInput(
        "physical_identity_unavailable".into(),
    ))
}

pub(crate) fn file_link_count(_: &File) -> Result<u64, NativeError> {
    Err(NativeError::InvalidInput(
        "physical_link_count_unavailable".into(),
    ))
}
pub(super) const DIRECTORY_NOT_EMPTY: Option<i32> = None;
