use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedControlProblem as Problem, FixedFileStamp,
    FixedLockedFile,
};
use crate::storage::maintenance_legacy_bootstrap::{raw_coordination, LegacySourceOwner};
use crate::storage::maintenance_legacy_guard::invalid;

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
