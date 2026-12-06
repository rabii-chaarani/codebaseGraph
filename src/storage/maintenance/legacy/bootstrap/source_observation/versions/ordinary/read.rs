use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::bootstrap::source_observation::accepted::accepted_source_observation,
    crate::storage::maintenance::legacy::bootstrap::source_observation::accepted::Accepted,
};

pub(super) fn accepted(
    prepared: &mut PreparedLegacyScope,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<Accepted>>, FixedControlError> {
    if !prepared.binding.is_current()? {
        return Ok(None);
    }
    accepted_source_observation(&prepared.location.root, &prepared.paths.controls, memory)
}
