mod value;

pub(super) use self::value::scalar;

use super::{File, ProjectionFailure};
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::inspection::projection::config::ConfigField,
    crate::storage::maintenance::inspection::projection::config::StringSpan,
    crate::storage::maintenance::inspection::projection::decode::decode_string_into,
};

pub(super) fn field(
    file: &File,
    token: JsonToken,
    decoded_len: u64,
) -> Result<Option<ConfigField>, ProjectionFailure> {
    if decoded_len > 16 {
        return Ok(None);
    }
    let mut bytes = [0; 16];
    let len = decoded_len as usize;
    decode_string_into(file, span(token, decoded_len), &mut bytes[..len])?;
    Ok(ConfigField::key(&bytes[..len]))
}

fn span(token: JsonToken, decoded_bytes: u64) -> StringSpan {
    StringSpan {
        start: token.start,
        end: token.end,
        decoded_bytes,
    }
}
