use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
    FixedLockedFile,
};
use crate::storage::maintenance::legacy::guard::invalid;
use {
    crate::storage::maintenance::legacy::bootstrap::raw_coordination,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
};

pub(super) fn verify(
    owner: &LegacySourceOwner,
    guard: &FixedLockedFile,
) -> Result<(), FixedControlError> {
    if FixedFileStamp::capture(guard.file(), Kind::File)?.identity() != owner.record.root_use
        || raw_coordination(guard.file())? != owner.artifact_header
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
