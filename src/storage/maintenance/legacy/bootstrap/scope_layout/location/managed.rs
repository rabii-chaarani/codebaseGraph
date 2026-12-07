mod validation;

use super::Location;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;
use std::path::Path;

pub(super) fn describe(
    target: &MaintenanceTarget,
    root: &Path,
    member: &Path,
    kind: LegacyScopeKind,
    memory: &CleanupMemory,
) -> Result<Location, FixedControlError> {
    validation::root(target, root, member, memory)?;
    let name = validation::member_name(member)?;
    let mut member_name = [0; 128];
    member_name[..name.len()].copy_from_slice(name);
    Ok(Location {
        kind,
        root: root.to_owned(),
        artifact: root.join("artifacts"),
        member: member.to_owned(),
        database: member.join("graph.ldb"),
        manifest: member.join("manifest.json"),
        writer: root.join("writer.lock"),
        key: [0; 64],
        member_name,
        member_len: name.len(),
    })
}
