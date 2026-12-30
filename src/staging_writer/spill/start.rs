use super::*;
impl<T: SpillRecord> SortedStream<T> {
    pub(super) fn open(
        descriptors: &[RunDescriptor],
        metrics: SpillMetrics,
        cleanup_when_exhausted: bool,
    ) -> Result<Self, NativeError> {
        let mut stream = Self::empty(descriptors.len(), metrics)?;
        let cleanup = inputs::prepare(descriptors, cleanup_when_exhausted)?;
        for (index, descriptor) in descriptors.iter().enumerate() {
            let reader = inputs::open(cleanup.as_ref(), descriptor, index)?;
            stream.readers.push(Some(reader));
            stream.refill(index)?;
        }
        // Only assume cleanup responsibility after every reader has opened successfully.
        stream.cleanup = cleanup;
        Ok(stream)
    }

    fn empty(count: usize, metrics: SpillMetrics) -> Result<Self, NativeError> {
        let mut readers = Vec::new();
        readers
            .try_reserve_exact(count)
            .map_err(|_| NativeError::Io(io::Error::other("merge reader allocation failed")))?;

        Ok(Self {
            readers,
            heap: BinaryHeap::new(),
            heap_bytes: 0,
            outstanding_bytes: 0,
            pending_reader: None,
            metrics,
            cleanup: None,
        })
    }
}
