use std::path::Path;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

use super::{layout, owners, Budget};

pub(in crate::storage::maintenance::lifecycle::workspace_gate::prepare) fn reserve(
    root: &Path,
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
) -> Result<Budget, FixedControlError> {
    let path_bytes = layout::path_bytes(root, domain)?;
    let reservation = memory
        .reserve(path_bytes)
        .map_err(FixedControlError::Resource)?;
    let scratch = owners::scratch(memory)?;
    let visit = memory
        .reserve(4096)
        .map_err(FixedControlError::Resource)?
        .bytes(4096)
        .map_err(FixedControlError::Resource)?;
    let epoch = owners::epoch(domain, memory)?;

    Ok(Budget {
        reservation,
        scratch,
        visit,
        epoch,
    })
}
