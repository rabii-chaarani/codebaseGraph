use super::super::{active::ActiveSource, MaintenanceTarget};
use super::Site;
use crate::storage::inventory::default_direct;
use crate::storage::layout::direct::bundle::artifact_root_for;
use crate::storage::locks::path_identity;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::invalid;

pub(in super::super) fn discover(
    target: &MaintenanceTarget,
    active: &ActiveSource,
    in_cohort: bool,
) -> Result<Option<Site>, FixedControlError> {
    let state = path_identity(&target.state_root).map_err(|_| invalid())?;
    if active
        .version
        .is_some_and(|source| source.root_identity() != state)
    {
        return Ok(None);
    }
    let pair = default_direct(target);
    if active.version.is_none() && (!pair.database.is_file() || !pair.manifest.is_file()) {
        return Ok(None);
    }
    let conventional = target.state_root.join("artifacts");
    let keyed = artifact_root_for(&pair.database, &pair.manifest);
    let artifact = if in_cohort && conventional.is_dir() {
        conventional
    } else {
        keyed
    };
    Ok(Some(Site {
        storage: target.state_root.clone(),
        member: target.state_root.clone(),
        artifact,
    }))
}
