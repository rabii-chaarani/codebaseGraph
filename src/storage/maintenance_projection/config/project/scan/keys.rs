mod value;

pub(super) use self::value::scalar;

use super::{File, ProjectionFailure};
use crate::storage::{
    maintenance_json::JsonToken,
    maintenance_projection::{
        config::{ConfigField, StringSpan},
        decode::decode_string_into,
    },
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
