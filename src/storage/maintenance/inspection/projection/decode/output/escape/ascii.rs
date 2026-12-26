use super::ProjectionFailure;

pub(super) fn decode(escape: u8) -> Result<&'static [u8], ProjectionFailure> {
    let bytes: &[u8] = match escape {
        b'"' => b"\"",
        b'\\' => b"\\",
        b'/' => b"/",
        b'b' => b"\x08",
        b'f' => b"\x0c",
        b'n' => b"\n",
        b'r' => b"\r",
        b't' => b"\t",
        _ => return Err(ProjectionFailure::InvalidString),
    };
    Ok(bytes)
}
