use super::super::super::locks::{FixedFileStamp, RootedDirectory};
use super::super::super::maintenance_budget::CleanupMemory;
use super::{scope::observe_scope, OriginScope};
use crate::error::NativeError;

/// Existing-only fixed root/cohort/binding facts. The observation grants no
/// producer capability, reference completeness, lifecycle or mutation authority.
pub(crate) fn observe_artifact_root_scope(
    root: &RootedDirectory,
    memory: &CleanupMemory,
) -> Result<Option<OriginScope>, NativeError> {
    let _floor = memory
        .reserve(
            8192 + std::mem::size_of::<OriginScope>() * 2
                + std::mem::size_of::<FixedFileStamp>() * 8,
        )
        .map_err(|_| NativeError::InvalidInput("artifact_scope_memory_limit".into()))?;
    observe_scope(root)
}
