use super::*;
impl<T: SpillRecord> SortedStream<T> {
    pub(in crate::staging_writer) fn next(&mut self) -> Result<Option<T>, NativeError> {
        Ok(self.next_encoded()?.map(|item| item.record))
    }

    pub(super) fn next_encoded(&mut self) -> Result<Option<HeapItem<T>>, NativeError> {
        if self.outstanding_bytes > 0 {
            self.metrics.release_live(self.outstanding_bytes);
            self.outstanding_bytes = 0;
        }
        if let Some(reader_index) = self.pending_reader.take() {
            self.refill(reader_index)?;
        }
        let Some(item) = self.heap.pop() else {
            if self.cleanup_when_exhausted {
                self.cleanup_inputs()?;
            }
            return Ok(None);
        };
        self.heap_bytes = self.heap_bytes.saturating_sub(item.accounted_bytes);
        self.outstanding_bytes = item.accounted_bytes;
        self.pending_reader = Some(item.reader_index);
        Ok(Some(item))
    }
}
