use std::fs::File;

use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
};

use super::input::positional;
use super::KeyIndex;

pub(super) fn artifact_key(file: &File, token: JsonToken, keys: &mut KeyIndex) -> bool {
    match token.kind {
        TokenKind::Null => true,
        TokenKind::String {
            key: false,
            decoded_len: 64,
            ..
        } => {
            let mut bytes = [0; 66];
            token.end.saturating_sub(token.start) == 66
                && positional::read(file, token.start, &mut bytes).ok() == Some(66)
                && bytes[0] == b'"'
                && bytes[65] == b'"'
                && keys.insert(&bytes[1..65])
        }
        _ => false,
    }
}

pub(super) fn version(file: &File, token: JsonToken) -> bool {
    let mut bytes = [0; 1];
    token.end.saturating_sub(token.start) == 1
        && positional::read(file, token.start, &mut bytes).ok() == Some(1)
        && bytes[0] == b'5'
}
