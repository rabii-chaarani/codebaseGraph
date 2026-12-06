use super::NativeUnknown;
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
};

pub(super) fn depth_after(depth: u64, token: JsonToken) -> Result<u64, NativeUnknown> {
    match token.kind {
        TokenKind::ObjectStart if depth != 0 || token.start == 0 => Ok(depth + 1),
        TokenKind::ArrayStart if depth != 0 => Ok(depth + 1),
        TokenKind::ObjectEnd | TokenKind::ArrayEnd => {
            depth.checked_sub(1).ok_or(NativeUnknown::InvalidRange)
        }
        TokenKind::ObjectStart | TokenKind::ArrayStart => Err(NativeUnknown::UnsupportedLayout),
        _ if depth == 0 => Err(NativeUnknown::UnsupportedLayout),
        _ => Ok(depth),
    }
}
