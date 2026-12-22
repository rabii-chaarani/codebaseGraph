use super::*;
use crate::storage::locks::file_identity;
impl<T: SpillRecord> SortedStream<T> {
    // Intermediate merges still retain their inputs until finish_output.
    // A final stream refills only after the caller consumed its last item.
    pub(super) fn retire(&mut self, index: usize) -> Result<(), NativeError> {
        if let Some(inputs) = &self.cleanup {
            if let Some(reader) = self.readers[index].take() {
                let id = file_identity(reader.reader.get_ref())?;
                drop(reader);
                inputs.root.unlink_file(&inputs.names[index], id)?;
            }
        }
        Ok(())
    }

    pub(super) fn cleanup_inputs(&mut self) -> Result<(), NativeError> {
        for i in 0..self.readers.len() {
            self.retire(i)?;
        }
        self.cleanup = None;
        Ok(())
    }
}

impl<T: SpillRecord> Drop for SortedStream<T> {
    fn drop(&mut self) {
        self.metrics
            .release_live(self.heap_bytes.saturating_add(self.outstanding_bytes));
        for i in 0..self.readers.len() {
            let _ = self.retire(i);
        }
    }
}
