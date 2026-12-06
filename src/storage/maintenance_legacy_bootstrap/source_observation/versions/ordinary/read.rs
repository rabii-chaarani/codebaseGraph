use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_bootstrap::source_observation::accepted::{
    accepted_source_observation, Accepted,
};
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;

pub(super) fn accepted(
    prepared: &mut PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<Accepted>>, FixedControlError> {
    if !prepared.binding.is_current()? {
        return Ok(None);
    }
    accepted_source_observation(&prepared.location.root, &prepared.paths.controls, memory)
}
