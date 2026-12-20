use crate::storage::locks;
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    stamp: Option<locks::FixedFileStamp>,
    parent: &locks::RootedDirectory,
    scratch: &mut locks::FixedControlScratch,
) -> Result<(File, bool), locks::FixedControlError> {
    if let Some(stamp) = stamp {
        let file = locks::open_fixed_control(path, locks::FixedControlKind::File, true, scratch)?;
        stamp.recheck(&file)?;
        return Ok((file, false));
    }
    let name = path
        .file_name()
        .ok_or_else(|| invalid(locks::FixedControlProblem::InvalidRecord))?
        .as_encoded_bytes();
    Ok((parent.create_new(name)?, true))
}
