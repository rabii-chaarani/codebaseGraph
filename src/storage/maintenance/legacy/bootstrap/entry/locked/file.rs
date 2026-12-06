use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    stamp: Option<FixedFileStamp>,
    parent: &RootedDirectory,
    scratch: &mut FixedControlScratch,
) -> Result<(File, bool), FixedControlError> {
    if let Some(stamp) = stamp {
        let file = open_fixed_control(path, Kind::File, true, scratch)?;
        stamp.recheck(&file)?;
        return Ok((file, false));
    }
    let name = path
        .file_name()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .as_encoded_bytes();
    Ok((parent.create_new(name)?, true))
}
