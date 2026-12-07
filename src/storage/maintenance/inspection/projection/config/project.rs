mod number;
mod scan;

use super::{ConfigProjection, FixedFileStamp};
use std::fs::File;
use {
    crate::storage::locks::FixedControlKind,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::inspection::projection::fingerprint::fingerprint,
    crate::storage::maintenance::inspection::projection::fingerprint::require_fingerprint,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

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
