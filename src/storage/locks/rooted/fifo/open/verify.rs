use crate::storage::locks::{file_identity, rooted::anchor::native::native_io, FileIdentity};
use std::{
    fs::File,
    io,
    os::unix::fs::{FileTypeExt, MetadataExt},
};

pub(super) fn verify_fifo(file: &File, expected: FileIdentity, links: u64) -> io::Result<()> {
    let metadata = file.metadata()?;
    if !metadata.file_type().is_fifo()
        || metadata.nlink() != links
        || file_identity(file).map_err(native_io)? != expected
    {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(())
}
