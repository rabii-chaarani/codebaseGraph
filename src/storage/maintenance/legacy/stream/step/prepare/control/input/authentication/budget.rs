use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::legacy::stream::protocol::header::geometry::HEADER_BYTES,
    crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep,
};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, FixedControlError> {
    memory
        .reserve(std::mem::size_of::<PreparedLegacyStreamStep>() + HEADER_BYTES * 3 + 8192)
        .map_err(FixedControlError::Resource)
}
