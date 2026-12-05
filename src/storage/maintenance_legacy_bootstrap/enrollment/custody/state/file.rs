use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, FixedFileStamp,
    RootedDirectory,
};
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;
use crate::storage::maintenance_legacy_guard::{LegacyScopeKind, ADMIN_STATE, STATE};
use std::fs::File;

pub(super) fn open(
    prepared: &mut PreparedLegacyScope,
    root: &RootedDirectory,
    stamp: Option<FixedFileStamp>,
) -> Result<(File, bool), FixedControlError> {
    if let Some(stamp) = stamp {
        let file = open_fixed_control(
            &prepared.paths.controls[1],
            Kind::File,
            true,
            &mut prepared.captured.scratch,
        )?;
        stamp.recheck(&file)?;
        return Ok((file, false));
    }
    let name = if prepared.location.kind == LegacyScopeKind::ManagedAdministration {
        ADMIN_STATE
    } else {
        STATE
    };
    Ok((root.create_new(name)?, true))
}
