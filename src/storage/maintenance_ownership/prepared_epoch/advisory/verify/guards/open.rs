use std::path::Path;

use crate::storage::locks::{
    open_fixed_control, FixedControlError as Error, FixedControlKind as Kind, FixedControlScratch,
    FixedLockedFile, LockMode,
};

pub(super) fn pin(
    path: &Path,
    write: bool,
    mode: LockMode,
    scratch: &mut FixedControlScratch,
) -> Result<Option<FixedLockedFile>, Error> {
    let file = open_fixed_control(path, Kind::File, write, scratch)?;
    FixedLockedFile::try_lock(file, mode)
}
