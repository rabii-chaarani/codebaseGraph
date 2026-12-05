pub(super) mod early;
mod payload;

use super::directories::Directories;
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) struct UseGuards {
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) root_use: FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) native: FixedLockedFile,
    pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) family: FixedLockedFile,
}

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) fn acquire(
    prepared: &mut PreparedLegacyScope,
    directories: &Directories,
    grant: &mut MutationGrant,
) -> Result<UseGuards, FixedControlError> {
    let [family, native, root_use] = payload::acquire(prepared, directories, grant)?;
    Ok(UseGuards {
        root_use,
        native,
        family,
    })
}
