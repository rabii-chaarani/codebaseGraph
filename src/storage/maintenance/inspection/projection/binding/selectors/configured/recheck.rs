use super::{ConfigPaths, FixedControlScratch, ProjectionFailure};
use crate::storage::locks::{open_fixed_control, FixedControlKind};

pub(super) fn source(
    paths: &ConfigPaths<'_>,
    scratch: &mut FixedControlScratch,
) -> Result<(), ProjectionFailure> {
    let current = open_fixed_control(paths.config_file, FixedControlKind::File, false, scratch)
        .map_err(|_| ProjectionFailure::Changed)?;
    paths
        .projection
        .source()
        .recheck(&current)
        .map_err(|_| ProjectionFailure::Changed)
}
