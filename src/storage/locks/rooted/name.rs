pub(super) fn checked_relative_name(name: &[u8]) -> std::io::Result<[u8; 256]> {
    if name.is_empty()
        || name.len() >= 256
        || name == b"."
        || name == b".."
        || name
            .iter()
            .any(|byte| !byte.is_ascii() || matches!(*byte, b'/' | b'\\' | b':' | 0))
    {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut native = [0; 256];
    native[..name.len()].copy_from_slice(name);
    Ok(native)
}
