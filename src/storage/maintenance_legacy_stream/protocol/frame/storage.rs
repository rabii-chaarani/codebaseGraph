use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, ReservedBytes};
use crate::storage::maintenance_legacy_stream::protocol::frame::record::LegacyStreamFrame;

pub(super) fn reserve(
    memory: &CleanupMemory,
    len: usize,
) -> Result<ReservedBytes, FixedControlError> {
    memory
        .reserve(len + std::mem::size_of::<LegacyStreamFrame>())
        .map_err(FixedControlError::Resource)?
        .bytes(len)
        .map_err(FixedControlError::Resource)
}
