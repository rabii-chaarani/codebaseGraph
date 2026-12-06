mod pointer;

use crate::storage::layout::managed::paths::generation_root;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(super) fn verify(
    path: &Path,
    root: &Path,
    member: &Path,
    stamp: Option<FixedFileStamp>,
    scratch: &mut FixedControlScratch,
) -> Result<(), FixedControlError> {
    let mut file = open_fixed_control(path, Kind::File, false, scratch)?;
    let stamp = stamp.ok_or_else(|| invalid(Problem::Changed))?;
    let active = pointer::read(&mut file, stamp.len())?;
    if active.schema_version != 2
        || generation_root(root, &active.generation_id)
            .map_err(|_| invalid(Problem::InvalidRecord))?
            == member
    {
        return Err(invalid(Problem::Busy));
    }
    stamp.recheck(&file)
}
