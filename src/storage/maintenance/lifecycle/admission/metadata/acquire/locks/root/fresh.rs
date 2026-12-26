use super::super::super::super::super::{open_fixed_control, Kind};
use super::{
    invalid, AdmissionError, FixedLockedFile, LockMode, MutationGrant, PreparedPrivateMetadata,
    Problem,
};

pub(super) fn lock(
    prepared: &mut PreparedPrivateMetadata,
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, AdmissionError> {
    grant.take_entry()?;
    let file = open_fixed_control(
        &prepared.root_use.path,
        Kind::File,
        false,
        &mut prepared.scratch,
    )?;
    FixedLockedFile::try_lock(file, LockMode::Shared)?.ok_or_else(|| invalid(Problem::Busy))
}
