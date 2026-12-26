use super::{CleanupMemory, File, FixedControlError, FixedFileStamp};
use crate::storage::maintenance::legacy::generations_engine::{invalid, Job};

mod ancillary;
mod pair;
mod receipt;

use super::search::recognize_search;

/// Association stamps bind the native pair. Ancillary payloads also need
/// the exact producer format before their stamps can authorize retirement.
#[inline(never)]
pub(in super::super) fn recognize_leaf(
    job: &Job,
    index: u16,
    file: &mut File,
    stamp: FixedFileStamp,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    match index {
        0 | 1 => pair::verify(job, index, stamp),
        2..=6 | 12 => ancillary::verify(job, index, file, stamp, memory),
        7..=11 => recognize_search(index, file, stamp, memory),
        13 => receipt::verify(job, stamp),
        _ => Err(invalid()),
    }?;
    stamp.recheck(file)?;
    Ok(())
}
