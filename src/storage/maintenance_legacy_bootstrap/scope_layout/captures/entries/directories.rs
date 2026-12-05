use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedControlScratch};
use crate::storage::maintenance_legacy_bootstrap::entry::{capture, Entry};
use crate::storage::maintenance_legacy_bootstrap::scope_layout::location::Location;
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;

pub(super) fn entries(
    target: &MaintenanceTarget,
    location: &Location,
    scratch: &mut FixedControlScratch,
) -> Result<[Entry; 4], FixedControlError> {
    let optional_member = location.kind != LegacyScopeKind::DefaultDirect;
    Ok([
        capture(&location.root, Kind::Directory, false, scratch)?,
        capture(&target.repository_root, Kind::Directory, false, scratch)?,
        capture(&location.artifact, Kind::Directory, false, scratch)?,
        capture(&location.member, Kind::Directory, optional_member, scratch)?,
    ])
}
