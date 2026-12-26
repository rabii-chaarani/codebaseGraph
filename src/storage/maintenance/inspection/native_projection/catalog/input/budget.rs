use super::super::set::table::definition::SCRATCH_BYTES;
use super::super::tables::CatalogTableCell;
use super::super::{CatalogCursor, PROFILE_TABLES};
use super::{ByteSource, CleanupMemory, NativeUnknown};
use crate::storage::maintenance::collection::budget::MemoryReservation;
use crate::storage::maintenance::inspection::validation::ValidationIssue;

pub(in crate::storage::maintenance::inspection::native_projection::catalog) fn reserve<
    S: ByteSource + ?Sized,
>(
    memory: &CleanupMemory,
) -> Result<MemoryReservation, NativeUnknown> {
    let floor = std::mem::size_of::<CatalogCursor<'_, S>>()
        .checked_add(std::mem::size_of::<[CatalogTableCell; PROFILE_TABLES]>())
        .and_then(|n| n.checked_add(SCRATCH_BYTES))
        .and_then(|n| n.checked_add(512))
        .ok_or(NativeUnknown::Overflow)?;
    Ok(memory.reserve(floor).map_err(ValidationIssue::from)?)
}
