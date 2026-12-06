use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn compare(
    path: &Path,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
) -> Result<(), FixedControlError> {
    match (
        open_fixed_control(path, Kind::Directory, false, scratch),
        stamp,
    ) {
        (Ok(file), Some(stamp))
            if FixedFileStamp::capture(&file, Kind::Directory)?.identity() == stamp.identity() =>
        {
            Ok(())
        }
        (Err(FixedControlError::Io(error)), None) if error.kind() == ErrorKind::NotFound => Ok(()),
        _ => Err(invalid(Problem::Changed)),
    }
}
