use std::fs::File;

use crate::error::NativeError;
use crate::storage::layout::generation::file_evidence::stamp::stamp;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn read<const N: usize>(
    directory: &RootedDirectory,
    name: &[u8],
) -> Result<(File, [u8; N], FixedFileStamp), NativeError> {
    let file = directory.open_readonly_file(name)?;
    let (bytes, before) = read_handle(&file)?;
    Ok((file, bytes, before))
}

pub(crate) fn read_handle<const N: usize>(
    file: &File,
) -> Result<([u8; N], FixedFileStamp), NativeError> {
    let before = stamp(file)?;
    let bytes = exact(file)?;
    Ok((bytes, before))
}
