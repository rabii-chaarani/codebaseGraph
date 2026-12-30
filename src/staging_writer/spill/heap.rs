use super::*;
impl<T: SpillRecord> SortedStream<T> {
    pub(super) fn refill(&mut self, reader_index: usize) -> Result<(), NativeError> {
        let reader = self.readers[reader_index]
            .as_mut()
            .ok_or_else(|| NativeError::InvalidInput("retired merge reader".into()))?;
        let Some(encoded) = reader.read_record()? else {
            return self.retire(reader_index);
        };
        let record = serde_json::from_slice::<T>(&encoded)?;
        let key = record.sort_key();
        let accounted_bytes = heap_item_bytes::<T>(&key, &encoded)?;
        let next_heap_bytes = self
            .heap_bytes
            .checked_add(accounted_bytes)
            .ok_or_else(|| NativeError::InvalidInput("merge accounting overflow".into()))?;
        self.heap
            .try_reserve(1)
            .map_err(|_| NativeError::Io(io::Error::other("merge heap allocation failed")))?;
        self.metrics.add_live(accounted_bytes);
        self.heap.push(HeapItem {
            key,
            reader_index,
            encoded,
            record,
            accounted_bytes,
        });
        self.heap_bytes = next_heap_bytes;
        Ok(())
    }
}
