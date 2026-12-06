use super::{ByteSource, CatalogCursor, CleanupMemory, NativeUnknown};

pub(super) fn skip<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
    physical: u8,
) -> Result<(), NativeUnknown> {
    // Numeric NULL payloads still occupy their declared width. Their bits
    // carry no value, including nonzero bits and nonfinite float encodings.
    let bytes = match physical {
        0 => return Ok(()),
        1 | 9 => 1,
        7 => 4,
        2 | 6 | 11 => 8,
        14 => 16,
        20 | 21 => return empty_text(reader, memory),
        _ => return Err(reader.fail(74)),
    };
    reader.skip(bytes)
}

fn empty_text<S: ByteSource + ?Sized>(
    reader: &mut CatalogCursor<'_, S>,
    memory: &CleanupMemory,
) -> Result<(), NativeUnknown> {
    let text = reader.text(memory)?;
    if text.start != text.end {
        return Err(reader.fail(86));
    }
    Ok(())
}
