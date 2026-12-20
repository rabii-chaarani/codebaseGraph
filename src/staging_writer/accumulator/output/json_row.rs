use super::*;
impl JsonTableSink {
    pub(super) fn append(&mut self, encoded: &[u8]) -> Result<(), NativeError> {
        self.rotate(encoded.len())?;
        if !self.first_row {
            write_row(&mut self.writer, &mut self.current_bytes, b",", "JSON")?;
        }
        write_row(&mut self.writer, &mut self.current_bytes, encoded, "JSON")?;
        self.first_row = false;
        self.row_count = self
            .row_count
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("staging row count overflow".to_string()))?;
        Ok(())
    }
}
