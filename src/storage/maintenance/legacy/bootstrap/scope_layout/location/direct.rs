mod key;
mod validation;

use super::Location;
use crate::storage::inventory::{DirectPair, MaintenanceTarget};
use crate::storage::layout::direct::controls::writer_lock_path;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;
use std::path::Path;

pub(super) fn describe(
    target: &MaintenanceTarget,
    pair: &DirectPair,
    artifact_root: &Path,
) -> Result<Location, FixedControlError> {
    validation::pair(target, pair, artifact_root)?;
    validation::artifact(target, pair, artifact_root)?;
    let key = key::encode(pair);
    Ok(Location {
        kind: LegacyScopeKind::DefaultDirect,
        root: target.state_root.clone(),
        artifact: artifact_root.to_owned(),
        member: target.state_root.clone(),
        database: pair.database.clone(),
        manifest: pair.manifest.clone(),
        writer: writer_lock_path(&pair.database, &pair.manifest),
        key,
        member_name: [0; 128],
        member_len: 0,
    })
}
