use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    read_fixed_control, FileIdentity, FixedControlError as Error, FixedControlScratch,
    FixedFileStamp,
};
use crate::storage::maintenance::collection::budget::ReservedBytes;

mod pin;

pub(super) use pin::reopen;

pub(super) fn observe(
    path: &Path,
    expected: FileIdentity,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<(File, FixedFileStamp, usize), Error> {
    let (mut file, stamp) = pin::observed(path, expected, scratch)?;
    let len = read_fixed_control(&mut file, &stamp, read)?;
    Ok((file, stamp, len))
}
