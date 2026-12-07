use super::super::super::super::{
    invalid, open_fixed_control, AdmissionError, Entry, FixedControlScratch, Problem,
};
use super::super::stamp::check;
use crate::storage::locks::file_identity;
use std::fs::File;
use std::io::ErrorKind;

pub(super) fn recheck(
    index: usize,
    entry: &Entry,
    pin: Option<&File>,
    scratch: &mut FixedControlScratch,
) -> Result<(), AdmissionError> {
    match (
        open_fixed_control(&entry.path, entry.kind, false, scratch),
        entry.stamp,
        pin,
    ) {
        (Ok(file), Some(stamp), Some(pin)) => {
            if file_identity(pin).map_err(|_| invalid(Problem::Changed))? != stamp.identity() {
                return Err(invalid(Problem::Changed));
            }
            check(index, stamp, &file)
        }
        (Err(AdmissionError::Io(error)), None, None) if error.kind() == ErrorKind::NotFound => {
            Ok(())
        }
        (Err(error), _, _) => Err(error),
        _ => Err(invalid(Problem::Changed)),
    }
}
