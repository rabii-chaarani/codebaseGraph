pub(super) mod early;
mod payload;

use super::directories::Directories;
use crate::storage::locks::{FixedControlError, FixedLockedFile};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) struct UseGuards {
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) root_use: FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) native: FixedLockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) family: FixedLockedFile,
}

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) fn acquire(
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
