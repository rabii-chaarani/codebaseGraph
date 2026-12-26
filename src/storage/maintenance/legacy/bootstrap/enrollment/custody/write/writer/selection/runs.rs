use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::guard::invalid;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn verify(
    path: &Path,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.take_entry()?;
    match (
        open_fixed_control(path, Kind::Directory, false, scratch),
        stamp,
    ) {
        (Ok(file), Some(stamp)) => stamp.recheck(&file),
        (Err(FixedControlError::Io(error)), None) if error.kind() == ErrorKind::NotFound => Ok(()),
        (Err(error), _) => Err(error),
        _ => Err(invalid(Problem::Changed)),
    }
}
