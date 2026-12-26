use super::super::super::{
    ByteSource, CatalogCursor, CleanupMemory, NativePrimitiveMetadata, NativeUnknown,
    ValidationIssue, PROFILE_TABLES,
};
use super::NativeMetadataEvent;
use crate::storage::maintenance::collection::budget::MemoryReservation;

pub(super) fn reserve<S: ByteSource + ?Sized>(
    memory: &CleanupMemory,
) -> Result<MemoryReservation, NativeUnknown> {
    let floor = std::mem::size_of::<[u64; PROFILE_TABLES]>()
        .checked_add(std::mem::size_of::<[bool; PROFILE_TABLES]>())
        .and_then(|n| n.checked_add(std::mem::size_of::<CatalogCursor<'_, S>>()))
        .and_then(|n| n.checked_add(5 * std::mem::size_of::<NativePrimitiveMetadata>()))
        .and_then(|n| n.checked_add(std::mem::size_of::<NativeMetadataEvent>()))
        .and_then(|n| n.checked_add(512))
        .ok_or(NativeUnknown::Overflow)?;
    Ok(memory.reserve(floor).map_err(ValidationIssue::from)?)
}
