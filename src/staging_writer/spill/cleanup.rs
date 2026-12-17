use super::*;
impl<T: SpillRecord> SortedStream<T> {
    pub(super) fn cleanup_inputs(&mut self) -> Result<(), NativeError> {
        self.readers.clear();
        for path in std::mem::take(&mut self.input_paths) {
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }
}

impl<T: SpillRecord> Drop for SortedStream<T> {
    fn drop(&mut self) {
        self.metrics
            .release_live(self.heap_bytes.saturating_add(self.outstanding_bytes));
        self.heap_bytes = 0;
        self.outstanding_bytes = 0;
        if self.cleanup_when_exhausted && !self.input_paths.is_empty() {
            self.readers.clear();
            for path in std::mem::take(&mut self.input_paths) {
                if path.is_file() {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}
