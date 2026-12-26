use super::super::super::{invalid, AdmissionError, FixedFileStamp, Kind, Problem};
use std::fs::File;

pub(in crate::storage::maintenance::lifecycle::admission::confirmation) fn check(
    index: usize,
    stamp: FixedFileStamp,
    file: &File,
) -> Result<(), AdmissionError> {
    if index < 2 || index == 4 {
        return stamp.recheck(file);
    }
    if FixedFileStamp::capture(file, Kind::Directory)?.identity() != stamp.identity() {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
