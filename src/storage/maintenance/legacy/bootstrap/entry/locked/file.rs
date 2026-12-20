use crate::storage::{
    locks::{
        open_fixed_control, FixedControlError as Error, FixedControlKind as Kind,
        FixedControlProblem::InvalidRecord, FixedControlScratch, FixedFileStamp, RootedDirectory,
    },
    maintenance::legacy::guard::invalid,
};

use std::fs::File;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    stamp: Option<FixedFileStamp>,
    parent: &RootedDirectory,
    scratch: &mut FixedControlScratch,
) -> Result<(File, bool), Error> {
    if let Some(stamp) = stamp {
        let file = open_fixed_control(path, Kind::File, true, scratch)?;
        stamp.recheck(&file)?;
        return Ok((file, false));
    }
    let name = path
        .file_name()
        .ok_or_else(|| invalid(InvalidRecord))?
        .as_encoded_bytes();
    Ok((parent.create_new(name)?, true))
}
