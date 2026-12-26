use crate::storage::maintenance::legacy::engine::{
    CleanupMemory, FixedControlError, MemoryBox, ReferenceDomain,
};

use crate::storage::maintenance::lifecycle::ownership::{
    prepare_legacy_coverage, PreparedLegacyCoverage,
};
use std::path::Path;

mod header;

pub(super) fn prepare(
    storage: &Path,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedLegacyCoverage>>, FixedControlError> {
    let domain = ReferenceDomain::for_managed_root(storage).ok();
    let covered = header::present(storage)?;
    let Some(domain) = domain.as_ref().filter(|_| covered) else {
        return Ok(None);
    };
    prepare_legacy_coverage(domain, memory).map(Some)
}
