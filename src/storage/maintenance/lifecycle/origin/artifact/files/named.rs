use super::super::{ORIGIN_NAME, PAYLOAD_NAME};
use super::stable::stamp;
use crate::error::NativeError;
use std::fs::File;
use {
    crate::storage::locks::file_identity, crate::storage::locks::FileIdentity,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn open_stamped_receipt(
    directory: &RootedDirectory,
) -> Result<Option<(File, FixedFileStamp)>, NativeError> {
    match directory.open_readonly_file(ORIGIN_NAME) {
        Ok(file) => {
            let before = stamp(&file)?;
            Ok(Some((file, before)))
        }

        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn payload_identity(
    directory: &RootedDirectory,
) -> Result<FileIdentity, NativeError> {
    named_identity(directory, PAYLOAD_NAME)
}

pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn receipt_identity(
    directory: &RootedDirectory,
) -> Result<FileIdentity, NativeError> {
    named_identity(directory, ORIGIN_NAME)
}

fn named_identity(directory: &RootedDirectory, name: &[u8]) -> Result<FileIdentity, NativeError> {
    file_identity(&directory.open_readonly_file(name)?)
}
