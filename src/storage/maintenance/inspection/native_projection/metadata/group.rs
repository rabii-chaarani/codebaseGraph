use super::super::{ByteSource, CatalogCursor, NativeUnknown, PROFILE_PROPERTIES};
use super::NativeMetadataEvent;

mod column;
mod ready;

#[derive(Clone, Copy)]
struct Address {
    table: u64,
    group: u64,
}

pub(super) fn trace<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    table: u64,
    available: u64,
    chunks: &mut u64,
    emit: &mut impl FnMut(NativeMetadataEvent) -> Result<(), NativeUnknown>,
) -> Result<(), NativeUnknown> {
    let group = reader.u64()?;
    let _compression = reader.flag()?;
    if reader.byte()? != 0 {
        return Err(reader.fail(100));
    }
    if !reader.flag()? {
        return emit(NativeMetadataEvent::Group {
            table,
            group,
            columns: 0,
            rows: 0,
            start: 0,
        });
    }
    ready::trace(reader, Address { table, group }, available, chunks, emit)
}
