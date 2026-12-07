use crate::storage::inventory::{default_direct, DirectPair, MaintenanceTarget};
use crate::storage::layout::direct::bundle::artifact_root_for;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::Path;

pub(super) fn pair(
    target: &MaintenanceTarget,
    pair: &DirectPair,
    artifact_root: &Path,
) -> Result<(), FixedControlError> {
    if *pair != default_direct(target)
        || pair.database.parent() != Some(target.state_root.as_path())
        || pair.manifest != target.state_root.join("manifest.json")
        || artifact_root.parent() != Some(target.state_root.as_path())
    {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(())
}

pub(super) fn artifact(
    target: &MaintenanceTarget,
    pair: &DirectPair,
    artifact_root: &Path,
) -> Result<(), FixedControlError> {
    let conventional = target.state_root.join("artifacts");
    if artifact_root != conventional
        && artifact_root != artifact_root_for(&pair.database, &pair.manifest)
    {
        return Err(invalid(Problem::InvalidRecord));
    }
    if pair.database.to_str().is_none() || pair.manifest.to_str().is_none() {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(())
}
