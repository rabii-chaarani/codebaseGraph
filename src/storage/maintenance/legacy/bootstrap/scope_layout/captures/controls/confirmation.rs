use crate::storage::inventory::{default_direct, MaintenanceTarget};
use crate::storage::layout::direct::bundle::artifact_root_for;
use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedControlScratch};
use std::path::PathBuf;
use {
    crate::storage::maintenance::legacy::bootstrap::entry::capture,
    crate::storage::maintenance::legacy::bootstrap::entry::Entry,
};

pub(super) fn caches(
    target: &MaintenanceTarget,
    scratch: &mut FixedControlScratch,
) -> Result<[(PathBuf, Entry); 2], FixedControlError> {
    let pair = default_direct(target);
    let conventional = target.state_root.join("artifacts");
    let keyed = artifact_root_for(&pair.database, &pair.manifest);
    let conventional_entry = capture(&conventional, Kind::Directory, true, scratch)?;
    let keyed_entry = capture(&keyed, Kind::Directory, true, scratch)?;
    Ok([(conventional, conventional_entry), (keyed, keyed_entry)])
}
