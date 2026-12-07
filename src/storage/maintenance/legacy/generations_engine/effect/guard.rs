use crate::storage::locks::{
    FixedControlError, FixedControlProblem, FixedLockedFile, LockMode, RootedDirectory,
};
use crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope;
pub(in crate::storage::maintenance::legacy::generations_engine) fn lease(
    member: &RootedDirectory,
    mode: LegacyNativeScope,
) -> Result<Option<FixedLockedFile>, FixedControlError> {
    if mode == LegacyNativeScope::DefaultDirect {
        return Ok(None);
    }
    FixedLockedFile::try_lock(member.open_existing(b"lease.lock")?, LockMode::Exclusive)?
        .map(Some)
        .ok_or(FixedControlError::Invalid(FixedControlProblem::Busy))
}
