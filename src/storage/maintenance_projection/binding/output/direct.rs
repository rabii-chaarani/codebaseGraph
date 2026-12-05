mod local;

use super::{MaintenanceTarget, ProjectionFailure, Selectors};
use crate::storage::inventory::DirectPair;
use std::path::Path;

pub(super) fn select(
    target: &MaintenanceTarget,
    selected: &Selectors,
    conventional: &Path,
) -> Result<Option<DirectPair>, ProjectionFailure> {
    let direct = target
        .direct_pair
        .clone()
        .or_else(|| (!selected.managed).then_some(selected.direct.clone()));
    if let Some(pair) = &direct {
        if (!local::in_state(pair, conventional)
            && (selected.stamp.is_none() || pair != &selected.direct))
            || pair.database == pair.manifest
        {
            return Err(ProjectionFailure::InvalidObject);
        }
    }
    Ok(direct)
}
