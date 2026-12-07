use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind as Kind, FixedFileStamp,
    RootedDirectory,
};
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::ADMIN_STATE,
    crate::storage::maintenance::legacy::guard::STATE,
};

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
