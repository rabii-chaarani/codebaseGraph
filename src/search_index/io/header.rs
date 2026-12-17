use super::*;
pub(in crate::search_index) fn write_magic(
    writer: &mut impl Write,
    magic: &[u8; 8],
) -> Result<(), NativeError> {
    writer.write_all(magic)?;
    Ok(())
}

pub(in crate::search_index) fn read_magic(
    reader: &mut impl Read,
    expected: &[u8; 8],
) -> Result<(), NativeError> {
    let mut actual = [0_u8; 8];
    reader.read_exact(&mut actual)?;
    if actual != *expected {
        return Err(NativeError::InvalidInput(format!(
            "search sidecar has invalid file header: expected {}, found {}",
            String::from_utf8_lossy(expected),
            String::from_utf8_lossy(&actual)
        )));
    }
    Ok(())
}
