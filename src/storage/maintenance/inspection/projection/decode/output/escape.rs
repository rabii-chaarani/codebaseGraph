mod ascii;
mod unicode;

use super::{ProjectionFailure, StringReader};

pub(super) fn scalar<'a>(
    reader: &mut StringReader<'_>,
    byte: u8,
    encoded: &'a mut [u8; 4],
) -> Result<&'a [u8], ProjectionFailure> {
    if byte != b'\\' {
        encoded[0] = byte;
        return Ok(&encoded[..1]);
    }
    let escape = reader.byte()?;
    if escape == b'u' {
        return Ok(unicode::read_character(reader)?
            .encode_utf8(encoded)
            .as_bytes());
    }
    ascii::decode(escape)
}
