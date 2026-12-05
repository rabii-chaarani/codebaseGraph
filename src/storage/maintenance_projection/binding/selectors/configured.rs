mod fields;
mod recheck;

use super::{
    resolve::{self, ConfigPaths},
    Selectors,
};
use crate::storage::{
    inventory::MaintenanceTarget, locks::FixedControlScratch,
    maintenance_projection::ProjectionFailure,
};
use std::path::Path;

pub(super) fn apply(
    selected: &mut Selectors,
    target: &MaintenanceTarget,
    paths: &ConfigPaths<'_>,
    default_config: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<(), ProjectionFailure> {
    resolve::verify(paths, target, default_config)?;
    selected.apply_fields(paths)?;
    recheck::source(paths, scratch)
}
