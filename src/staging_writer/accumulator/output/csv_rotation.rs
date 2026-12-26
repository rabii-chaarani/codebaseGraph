use super::*;
impl ConnectorSink {
    pub(super) fn rotate(&mut self, length: usize) -> Result<(), NativeError> {
        let projected_bytes = self
            .current_bytes
            .checked_add(length)
            .ok_or_else(|| NativeError::InvalidInput("staging connector size overflow".into()))?;
        if self.rows_in_chunk > 0 && projected_bytes > self.chunk_limit {
            self.close_chunk()?;
            self.chunk_index = self.chunk_index.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("staging connector chunk index overflow".to_string())
            })?;
            self.open_chunk()?;
        }
        Ok(())
    }
}
