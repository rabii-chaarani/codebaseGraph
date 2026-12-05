use std::fs::File;

use crate::error::NativeError;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance_generation_gate::files::exact::exact;
use crate::storage::maintenance_generation_gate::files::stamp::stamp;

pub(in crate::storage::maintenance_generation_gate) fn read<const N: usize>(
    directory: &RootedDirectory,
    name: &[u8],
) -> Result<(File, [u8; N], FixedFileStamp), NativeError> {
    let file = directory.open_readonly_file(name)?;
    let before = stamp(&file)?;
    let bytes = exact(&file)?;
    Ok((file, bytes, before))
}
