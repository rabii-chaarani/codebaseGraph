use super::super::super::{CatalogCursor, ColumnCursor, NativeDataScratch, VersionCursor};
use super::ByteSource;

pub(super) fn add_bytes<S: ByteSource + ?Sized>(floor: usize) -> Option<usize> {
    floor
        .checked_add(std::mem::size_of::<[Option<ColumnCursor<'_, S>>; 5]>())
        .and_then(|n| n.checked_add(std::mem::size_of::<CatalogCursor<'_, S>>()))
        .and_then(|n| n.checked_add(std::mem::size_of::<VersionCursor<'_, S>>()))
        .and_then(|n| n.checked_add(std::mem::size_of::<NativeDataScratch>()))
}
