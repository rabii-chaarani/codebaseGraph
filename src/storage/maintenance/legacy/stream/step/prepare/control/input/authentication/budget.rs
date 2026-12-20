use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryReservation},
        legacy::stream::{
            protocol::header::geometry::HEADER_BYTES, step::PreparedLegacyStreamStep,
        },
    },
};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, FixedControlError> {
    memory
        .reserve(std::mem::size_of::<PreparedLegacyStreamStep>() + HEADER_BYTES * 3 + 8192)
        .map_err(FixedControlError::Resource)
}
