use super::{FixedControlError, MutationGrant, RootedDirectory};
use crate::storage::locks::is_directory_not_empty;

/// Empty-only disposal preserves every unrecognized neighbor.
pub(super) fn discard_empty(
    shard: &RootedDirectory,
    directory: &RootedDirectory,
    key: &[u8; 64],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.check_time()?;
    match shard.remove_empty_directory(key, directory.identity()) {
        Ok(()) => shard.sync_namespace()?,
        Err(error) if is_directory_not_empty(&error) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
