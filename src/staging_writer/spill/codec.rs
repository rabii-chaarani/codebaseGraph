use super::*;
pub(super) fn write_encoded(
    writer: &mut impl Write,
    encoded: &[u8],
    metrics: &SpillMetrics,
) -> Result<(), NativeError> {
    let length = u32::try_from(encoded.len()).map_err(|_| {
        NativeError::InvalidInput("spill record exceeds u32 encoding length".into())
    })?;
    writer.write_all(&length.to_le_bytes())?;
    writer.write_all(encoded)?;
    accounting::record_written(metrics, length);
    Ok(())
}

pub(in crate::staging_writer) fn encode_record<T: Serialize>(
    value: &T,
) -> Result<Vec<u8>, NativeError> {
    let mut writer = FallibleBuffer::default();
    serde_json::to_writer(&mut writer, value)?;
    Ok(writer.bytes)
}

pub(in crate::staging_writer) fn encode_output(
    encode: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<Vec<u8>, NativeError> {
    let mut writer = FallibleBuffer::default();
    encode(&mut writer)?;
    Ok(writer.bytes)
}
