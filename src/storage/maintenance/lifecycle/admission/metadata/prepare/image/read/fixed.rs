use super::super::super::super::super::{
    invalid, open_fixed_control, Entry, FixedFileStamp, Kind, Problem,
};
use super::{AdmissionError, File, FixedControlScratch};
use crate::storage::locks::read_fixed_range;

pub(super) fn image(
    file: &File,
    stamp: FixedFileStamp,
    bytes: &mut [u8],
) -> Result<(), AdmissionError> {
    if stamp.len() != bytes.len() as u64 {
        return Err(invalid(Problem::InvalidRecord));
    }
    read_fixed_range(file, 0, bytes)?;
    stamp.recheck(file)
}

pub(super) fn selector(
    entry: &Entry,
    bytes: &mut [u8],
    scratch: &mut FixedControlScratch,
) -> Result<File, AdmissionError> {
    let file = open_fixed_control(&entry.path, Kind::File, false, scratch)?;
    image(&file, entry.stamp.unwrap(), bytes)?;
    Ok(file)
}
