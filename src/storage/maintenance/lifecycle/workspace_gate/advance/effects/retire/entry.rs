use crate::storage::locks::{FileIdentity, FixedControlError, FixedLockedFile, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use super::super::super::super::names::NAMES;

mod guards;

pub(super) fn remove(
    root: &RootedDirectory,
    identity: FileIdentity,
    guards: &mut [Option<FixedLockedFile>; 3],
    index: usize,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    grant.check_time()?;
    if let Some(slot) = guards::slot(index) {
        drop(guards[slot].take());
    }
    if index >= 13 {
        root.remove_empty_directory(NAMES[index], identity)?;
    } else {
        root.unlink_file(NAMES[index], identity)?;
    }
    grant.check_time()?;
    root.sync_namespace().map_err(Into::into)
}
