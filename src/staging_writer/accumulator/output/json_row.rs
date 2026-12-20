use super::*;
impl JsonTableSink {
    pub(super) fn append(&mut self, encoded: &[u8]) -> Result<(), NativeError> {
        self.rotate(encoded.len())?;
        let writer = self.writer.as_mut().ok_or_else(|| {
            NativeError::InvalidInput("staging JSON writer is not open".to_string())
        })?;
        if !self.first_row {
            writer.write_all(b",")?;
            self.current_bytes = self.current_bytes.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("staging JSON byte count overflow".to_string())
            })?;
        }
        writer.write_all(encoded)?;
        self.current_bytes = self
            .current_bytes
            .checked_add(encoded.len())
            .ok_or_else(|| {
                NativeError::InvalidInput("staging JSON byte count overflow".to_string())
            })?;
        self.first_row = false;
        self.row_count = self
            .row_count
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("staging row count overflow".to_string()))?;
        Ok(())
    }
}
