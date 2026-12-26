use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::projection::project_binding;
use std::path::Path;
use {
    crate::storage::maintenance::legacy::guard::component,
    crate::storage::maintenance::legacy::guard::invalid,
};

pub(super) fn root(
    target: &MaintenanceTarget,
    root: &Path,
    member: &Path,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let projected = project_binding(target, memory).map_err(|_| invalid(Problem::InvalidRecord))?;
    if projected.storage != root || member.parent() != Some(root.join("generations").as_path()) {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(())
}

pub(super) fn member_name(member: &Path) -> Result<&[u8], FixedControlError> {
    let name = member
        .file_name()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .as_encoded_bytes();
    if !name.starts_with(b"gen-") || name.len() > 128 || !component(name) {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(name)
}
