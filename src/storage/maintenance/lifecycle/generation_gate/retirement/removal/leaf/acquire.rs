use crate::error::NativeError;
use crate::storage::locks::{FixedLockedFile, LockMode, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::retirement::grant::grant_error;

pub(super) fn lock(
    directory: &RootedDirectory,
    name: &[u8],
    grant: &mut MutationGrant,
) -> Result<FixedLockedFile, NativeError> {
    grant.check_time().map_err(grant_error)?;
    FixedLockedFile::try_lock(directory.open_readonly_file(name)?, LockMode::Exclusive)
        .map_err(|_| NativeError::InvalidInput("generation_removal_lock_invalid".into()))?
        .ok_or_else(|| NativeError::InvalidInput("generation_removal_lease_busy".into()))
}
