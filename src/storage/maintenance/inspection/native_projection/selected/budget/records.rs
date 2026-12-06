use super::super::super::{NativePrimitiveMetadata, NativeSelectedRow, StringSegment};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) fn add_bytes(floor: usize) -> Option<usize> {
    floor
        .checked_add(std::mem::size_of::<NativeSelectedRow>() * 2)
        .and_then(|n| n.checked_add(std::mem::size_of::<StringSegment>() * 2))
        .and_then(|n| n.checked_add(std::mem::size_of::<NativePrimitiveMetadata>() * 5))
        .and_then(|n| n.checked_add(std::mem::size_of::<[Span; 5]>() + 512))
}
