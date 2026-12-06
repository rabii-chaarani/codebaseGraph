use super::JsonFailure;

pub(super) fn decode_escape(escape: u8) -> Result<(u8, bool), JsonFailure> {
    match escape {
        b'"' | b'\\' => Ok((escape, true)),
        b'/' => Ok((b'/', false)),
        b'b' => Ok((8, true)),
        b'f' => Ok((12, true)),
        b'n' => Ok((10, true)),
        b'r' => Ok((13, true)),
        b't' => Ok((9, true)),
        _ => Err(JsonFailure::Malformed),
    }
}
