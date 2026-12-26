use super::*;
impl<T: SpillRecord> SortedSpool<T> {
    pub(super) fn insert(
        &mut self,
        key: T::Key,
        encoded: Vec<u8>,
        record_bytes: usize,
    ) -> Result<(), NativeError> {
        self.buffered.push(BufferedRecord { key, encoded });
        self.buffered_bytes = self
            .buffered_bytes
            .checked_add(record_bytes)
            .ok_or_else(|| NativeError::InvalidInput("spill record size overflow".into()))?;
        if self.buffered_bytes >= self.chunk_limit {
            self.flush()?;
        }
        Ok(())
    }
}
