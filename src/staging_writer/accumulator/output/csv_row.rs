use super::*;
impl ConnectorSink {
    pub(super) fn append(&mut self, encoded: &[u8]) -> Result<(), NativeError> {
        self.rotate(encoded.len())?;
        write_row(
            &mut self.writer,
            &mut self.current_bytes,
            encoded,
            "connector",
        )?;
        self.rows_in_chunk = self.rows_in_chunk.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("staging connector chunk row count overflow".to_string())
        })?;
        self.row_count = self.row_count.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("staging connector row count overflow".to_string())
        })?;
        Ok(())
    }
}
