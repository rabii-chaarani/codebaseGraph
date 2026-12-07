use crate::storage::maintenance::legacy::engine::{MaintenanceTarget, PathBuf};

use crate::storage::inventory::{default_direct, DirectPair};
use crate::storage::layout::direct::bundle::artifact_root_for;

pub(super) fn locate(target: &MaintenanceTarget) -> Option<(DirectPair, PathBuf)> {
    let pair = default_direct(target);
    if !pair.database.is_file() || !pair.manifest.is_file() {
        return None;
    }
    let conventional = target.state_root.join("artifacts");
    let keyed = artifact_root_for(&pair.database, &pair.manifest);
    let artifact = if conventional.is_dir() {
        conventional
    } else {
        keyed
    };
    if !artifact.is_dir() {
        return None;
    }
    Some((pair, artifact))
}
