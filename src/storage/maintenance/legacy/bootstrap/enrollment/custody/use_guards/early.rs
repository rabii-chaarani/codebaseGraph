use super::{acquire as acquire_guards, Directories, UseGuards};
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use crate::storage::maintenance::lifecycle::ownership::PreparedAutomaticDirect;

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment::custody) fn acquire(
    prepared: &mut PreparedLegacyScope,
    directories: &Directories,
    writer: &FixedLockedFile,
    automatic: Option<&mut PreparedAutomaticDirect>,
    grant: &mut MutationGrant,
) -> Result<Option<UseGuards>, FixedControlError> {
    let Some(automatic) = automatic else {
        return Ok(None);
    };
    let guards = acquire_guards(prepared, directories, grant)?;
    automatic.verify(
        &directories.root,
        &directories.artifact,
        writer,
        &guards.root_use,
        grant,
    )?;
    Ok(Some(guards))
}
