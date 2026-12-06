use super::Entry;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::fs::File;

pub(super) fn verify(file: &File, entry: Entry) -> Result<(), FixedControlError> {
    let current = FixedFileStamp::capture(file, entry.kind)?;
    let expected = entry.stamp.ok_or_else(|| invalid(Problem::Changed))?;
    if entry.kind == Kind::Directory {
        if current.identity() != expected.identity() {
            return Err(invalid(Problem::Changed));
        }
    } else {
        expected.recheck(file)?;
    }
    Ok(())
}
