use crate::storage::locks::{
    FixedControlError, FixedControlProblem as Problem, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(super) fn verify_empty(path: &Path, stamp: FixedFileStamp) -> Result<(), FixedControlError> {
    let directory = RootedDirectory::open_readonly_root(path, stamp.identity())?;
    let mut bytes = [0; 4096];
    let mut nonempty = false;
    directory.visit_entries(&mut bytes, &mut |_| {
        nonempty = true;
        Ok(())
    })?;
    stamp.recheck(&directory.pin_handle()?)?;
    if nonempty {
        return Err(invalid(Problem::Busy));
    }
    Ok(())
}
