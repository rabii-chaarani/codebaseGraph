use super::{ByteSource, CatalogCursor, CatalogTableCell, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) fn validate<S: ByteSource + ?Sized>(
    reader: &CatalogCursor<'_, S>,
    entry: Span,
    index: Span,
    table: CatalogTableCell,
) -> Result<(), NativeUnknown> {
    if !reader.concat_matches(index, b"pk_", table.name, b"_id")? {
        return Err(reader.fail(84));
    }
    let mut prefix = [0; 21];
    let start = write_prefix(&mut prefix, table.id);
    if !reader.concat_matches(entry, &prefix[start..], index, b"")? {
        return Err(reader.fail(85));
    }
    Ok(())
}

fn write_prefix(prefix: &mut [u8; 21], mut table: u64) -> usize {
    prefix[20] = b'_';
    let mut cursor = 20;
    loop {
        cursor -= 1;
        prefix[cursor] = b'0' + (table % 10) as u8;
        table /= 10;
        if table == 0 {
            return cursor;
        }
    }
}
