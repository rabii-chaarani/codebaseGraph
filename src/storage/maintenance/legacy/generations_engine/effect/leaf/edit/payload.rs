use super::{FixedControlError, MutationGrant, Removal};
use crate::storage::maintenance::legacy::generations_engine::invalid;

mod absence;

pub(super) fn remove(
    removal: &Removal<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if let Some(file) = removal.file {
        let stamp = removal.stamp.ok_or_else(invalid)?;
        stamp.recheck(file)?;
        stamp.recheck(&removal.parent.open_readonly_file(removal.name)?)?;
        grant.check_time()?;
        removal.parent.unlink_file(removal.name, stamp.identity())?;
        removal.parent.sync_namespace()?;
    } else {
        absence::verify(removal)?;
    }
    Ok(())
}
