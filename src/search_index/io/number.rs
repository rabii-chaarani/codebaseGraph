use super::*;
pub(in crate::search_index) fn write_u32(
    writer: &mut impl Write,
    value: u32,
) -> Result<(), NativeError> {
    writer.write_all(&value.to_le_bytes())?;
    Ok(())
}

pub(in crate::search_index) fn read_u32(reader: &mut impl Read) -> Result<u32, NativeError> {
    let mut bytes = [0_u8; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

pub(in crate::search_index) fn write_u64(
    writer: &mut impl Write,
    value: u64,
) -> Result<(), NativeError> {
    writer.write_all(&value.to_le_bytes())?;
    Ok(())
}

pub(in crate::search_index) fn read_u64(reader: &mut impl Read) -> Result<u64, NativeError> {
    let mut bytes = [0_u8; 8];
    reader.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}
