use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp, FixedLockedFile,
};
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn require(
    guard: &FixedLockedFile,
    expected: FileIdentity,
) -> Result<(), FixedControlError> {
    if FixedFileStamp::capture(guard.file(), Kind::File)?.identity() != expected {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
