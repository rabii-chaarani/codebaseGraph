use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    open_fixed_control, FileIdentity, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp,
};

pub(super) fn observed(
    path: &Path,
    expected: FileIdentity,
    scratch: &mut FixedControlScratch,
) -> Result<(File, FixedFileStamp), Error> {
    let file = open_fixed_control(path, Kind::File, false, scratch)?;
    let stamp = FixedFileStamp::capture(&file, Kind::File)?;
    if stamp.identity() != expected || stamp.len() > 1024 {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    Ok((file, stamp))
}

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::prepare::cohort::observation) fn reopen(
    path: &Path,
    stamp: &FixedFileStamp,
    scratch: &mut FixedControlScratch,
) -> Result<File, Error> {
    let file = open_fixed_control(path, Kind::File, false, scratch)?;
    stamp.recheck(&file)?;
    Ok(file)
}
