use super::*;
impl<T: SpillRecord> SortedSpool<T> {
    pub(in crate::staging_writer) fn push(&mut self, record: &T) -> Result<(), NativeError> {
        let encoded = encode_record(record)?;
        let key = record.sort_key();

        let record_bytes = allocation::<T>(encoded.capacity(), &key)?;
        let next_bytes = self
            .buffered_bytes
            .checked_add(record_bytes)
            .ok_or_else(|| NativeError::InvalidInput("spill record size overflow".into()))?;
        self.metrics.add_live(record_bytes);
        if !self.buffered.is_empty() && next_bytes > self.chunk_limit {
            if let Err(error) = self.flush() {
                self.metrics.release_live(record_bytes);
                return Err(error);
            }
        }
        if self.buffered.try_reserve_exact(1).is_err() {
            self.metrics.release_live(record_bytes);
            return Err(NativeError::Io(io::Error::other(
                "spill buffer allocation failed",
            )));
        }

        self.insert(key, encoded, record_bytes)
    }
}
pub(super) fn allocation<T: SpillRecord>(
    capacity: usize,
    key: &T::Key,
) -> Result<usize, NativeError> {
    capacity
        .checked_add(T::key_bytes(key))
        .and_then(|bytes| bytes.checked_add(LENGTH_PREFIX_BYTES))
        .and_then(|bytes| bytes.checked_add(std::mem::size_of::<BufferedRecord<T::Key>>()))
        .ok_or_else(|| NativeError::InvalidInput("spill record size overflow".into()))
}
