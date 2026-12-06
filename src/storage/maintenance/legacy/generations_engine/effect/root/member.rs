use super::{FixedControlError, RootAction};
use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::generations_engine::invalid;

mod controls;

pub(super) fn remove(
    parent: &RootedDirectory,
    name: &[u8],
    identity: FileIdentity,
    action: &mut RootAction,
    grant: &mut MutationGrant,
) -> Result<RootedDirectory, FixedControlError> {
    let directory = parent.open_directory(name)?;
    if directory.identity() != identity {
        return Err(invalid());
    }
    controls::lock(&directory, action)?;
    controls::verify(&directory, action)?;
    controls::remove(&directory, action, grant)?;
    grant.check_time()?;
    parent.remove_empty_directory(name, identity)?;
    parent.sync_namespace()?;
    Ok(directory)
}
