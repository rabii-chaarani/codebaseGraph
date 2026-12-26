use super::super::super::super::{
    invalid, open_fixed_control, AdmissionError, Entry, FixedControlScratch, FixedFileStamp, Kind,
    Problem,
};
use crate::storage::locks::file_identity;
use std::fs::File;

pub(super) fn check_root(
    entry: &Entry,
    scratch: &mut FixedControlScratch,
) -> Result<(), AdmissionError> {
    let current = open_fixed_control(&entry.path, Kind::Directory, false, scratch)?;
    if FixedFileStamp::capture(&current, Kind::Directory)?.identity()
        != entry.stamp.unwrap().identity()
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}

pub(super) fn check_parent(
    entry: &Entry,
    pin: &File,
    scratch: &mut FixedControlScratch,
) -> Result<(), AdmissionError> {
    let current = open_fixed_control(&entry.path, Kind::Directory, false, scratch)?;
    let expected = entry
        .stamp
        .ok_or_else(|| invalid(Problem::Changed))?
        .identity();
    if FixedFileStamp::capture(&current, Kind::Directory)?.identity() != expected
        || file_identity(pin).map_err(|_| invalid(Problem::Changed))? != expected
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
