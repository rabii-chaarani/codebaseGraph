use super::*;
impl ConnectorSink {
    pub(super) fn append(&mut self, encoded: &[u8]) -> Result<(), NativeError> {
        self.rotate(encoded.len())?;
        let writer = self.writer.as_mut().ok_or_else(|| {
            NativeError::InvalidInput("staging connector writer is not open".to_string())
        })?;
        writer.write_all(encoded)?;
        self.current_bytes = self
            .current_bytes
            .checked_add(encoded.len())
            .ok_or_else(|| {
                NativeError::InvalidInput("staging connector byte count overflow".to_string())
            })?;
        self.rows_in_chunk = self.rows_in_chunk.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("staging connector chunk row count overflow".to_string())
        })?;
        self.row_count = self.row_count.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("staging connector row count overflow".to_string())
        })?;
        Ok(())
    }
}
