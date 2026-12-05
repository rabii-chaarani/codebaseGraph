use super::{acquire as acquire_guards, Directories, UseGuards};
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;
use crate::storage::maintenance_ownership::PreparedAutomaticDirect;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment::custody) fn acquire(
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
