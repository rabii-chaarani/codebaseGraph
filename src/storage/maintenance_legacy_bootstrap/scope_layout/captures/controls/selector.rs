mod active;

use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedControlScratch};
use crate::storage::maintenance_legacy_bootstrap::entry::{self, Entry};
use crate::storage::maintenance_legacy_bootstrap::scope_layout::location::Location;
use crate::storage::maintenance_legacy_guard::LegacyScopeKind;
use std::path::PathBuf;

pub(super) fn capture(
    location: &Location,
    scratch: &mut FixedControlScratch,
) -> Result<Option<(PathBuf, Entry)>, FixedControlError> {
    if location.kind == LegacyScopeKind::DefaultDirect {
        return Ok(None);
    }
    let path = location.root.join("active.json");
    let entry = entry::capture(&path, Kind::File, false, scratch)?;
    if location.kind == LegacyScopeKind::ManagedGeneration {
        active::verify(
            &path,
            &location.root,
            &location.member,
            entry.stamp,
            scratch,
        )?;
    }
    Ok(Some((path, entry)))
}
