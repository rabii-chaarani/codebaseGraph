mod number;
mod scan;

use super::{ConfigProjection, FixedFileStamp};
use crate::storage::{
    locks::FixedControlKind,
    maintenance_budget::CleanupMemory,
    maintenance_projection::{
        fingerprint::{fingerprint, require_fingerprint},
        ProjectionFailure,
    },
};
use std::fs::File;

pub(crate) fn project_config(
    file: &File,
    memory: &CleanupMemory,
) -> Result<ConfigProjection, ProjectionFailure> {
    let floor = memory.reserve(std::mem::size_of::<ConfigProjection>() + 2048)?;
    number::require_bounded_parser()?;
    let source = FixedFileStamp::capture(file, FixedControlKind::File)
        .map_err(|_| ProjectionFailure::Changed)?;
    let fingerprint = fingerprint(file, memory)?;
    let fields = scan::read(file, memory)?;
    source
        .recheck(file)
        .map_err(|_| ProjectionFailure::Changed)?;
    require_fingerprint(file, memory, &fingerprint)?;
    Ok(ConfigProjection {
        fields,
        source,
        fingerprint,
        _floor: floor,
    })
}
