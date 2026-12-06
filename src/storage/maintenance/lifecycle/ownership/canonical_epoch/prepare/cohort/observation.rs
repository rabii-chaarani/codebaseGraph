use std::fs::File;
use std::path::Path;

use crate::storage::locks::{FixedControlError as Error, FixedControlScratch, FixedFileStamp};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::super::super::{ReferenceEpochRecord, REFERENCE_EPOCH_SIZE};

mod compact;
mod file;

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::prepare) struct Cohort {
    pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::prepare) stamp:
        FixedFileStamp,
    _current: File,
    _original: File,
}

pub(super) fn observe(
    path: &Path,
    expected: &ReferenceEpochRecord,
    prepared: &mut ReservedBytes,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<Cohort, Error> {
    let (_original, stamp, len) = file::observe(path, expected.cohort, read, scratch)?;
    compact::verify(
        expected,
        &mut prepared.as_mut_slice()[..REFERENCE_EPOCH_SIZE],
        &read.as_slice()[..len],
    )?;
    let _current = file::reopen(path, &stamp, scratch)?;
    Ok(Cohort {
        stamp,
        _current,
        _original,
    })
}
