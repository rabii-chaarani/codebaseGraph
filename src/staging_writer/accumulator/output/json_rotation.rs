use super::*;
impl JsonTableSink {
    pub(super) fn rotate(&mut self, length: usize) -> Result<(), NativeError> {
        let separator_bytes = usize::from(!self.first_row);
        let projected_bytes = self
            .current_bytes
            .checked_add(separator_bytes)
            .and_then(|bytes| bytes.checked_add(length))
            .and_then(|bytes| bytes.checked_add(2))
            .ok_or_else(|| NativeError::InvalidInput("staging JSON size overflow".into()))?;
        if !self.first_row && projected_bytes > self.chunk_limit {
            self.close_chunk()?;
            self.chunk_index = self.chunk_index.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("staging JSON chunk index overflow".to_string())
            })?;
            self.open_chunk()?;
        }
        Ok(())
    }
}
