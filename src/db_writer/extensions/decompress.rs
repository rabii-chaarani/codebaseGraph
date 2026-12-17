use super::*;
pub(super) fn bundled_extension_bytes(extension: &str) -> Result<Option<Vec<u8>>, NativeError> {
    let Some(compressed) = bundled_extension_xz(extension) else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    lzma_rs::xz_decompress(&mut Cursor::new(compressed), &mut bytes).map_err(|error| {
        NativeError::Database(format!(
            "failed to decompress bundled LadyBug {extension} extension: {error}"
        ))
    })?;
    Ok(Some(bytes))
}
