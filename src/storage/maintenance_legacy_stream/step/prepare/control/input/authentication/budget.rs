use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryReservation};
use crate::storage::maintenance_legacy_stream::{
    protocol::header::geometry::HEADER_BYTES, step::PreparedLegacyStreamStep,
};

pub(super) fn reserve(memory: &CleanupMemory) -> Result<MemoryReservation, FixedControlError> {
    memory
        .reserve(std::mem::size_of::<PreparedLegacyStreamStep>() + HEADER_BYTES * 3 + 8192)
        .map_err(FixedControlError::Resource)
}
