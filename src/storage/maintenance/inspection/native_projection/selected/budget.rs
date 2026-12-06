use super::super::ValidationIssue;
use super::mapping::SelectedMap;
use super::{ByteSource, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::collection::budget::MemoryReservation;

mod cursors;
mod records;

pub(super) fn reserve<S: ByteSource + ?Sized>(
    memory: &CleanupMemory,
) -> Result<MemoryReservation, NativeUnknown> {
    let floor = cursors::add_bytes::<S>(std::mem::size_of::<[SelectedMap; 4]>())
        .and_then(records::add_bytes)
        .ok_or(NativeUnknown::Overflow)?;
    Ok(memory.reserve(floor).map_err(ValidationIssue::from)?)
}
