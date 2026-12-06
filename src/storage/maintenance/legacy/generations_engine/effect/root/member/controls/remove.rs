use super::super::MutationGrant;
use super::super::{FixedControlError, RootAction, RootedDirectory};

pub(in super::super) fn remove(
    directory: &RootedDirectory,
    action: &RootAction,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    for leaf in action.controls.iter().flatten() {
        grant.check_time()?;
        directory.unlink_file(&leaf.name, leaf.stamp.identity())?;
    }
    directory.sync_namespace()?;
    Ok(())
}
