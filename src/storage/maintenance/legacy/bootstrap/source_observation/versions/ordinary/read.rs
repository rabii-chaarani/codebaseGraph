use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        legacy::bootstrap::{
            source_observation::accepted::{accepted_source_observation, Accepted},
            PreparedLegacyScope,
        },
    },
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
