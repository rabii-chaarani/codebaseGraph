use super::*;
impl<T: SpillRecord> SortedStream<T> {
    pub(super) fn open(
        descriptors: &[RunDescriptor],
        metrics: SpillMetrics,
        cleanup_when_exhausted: bool,
    ) -> Result<Self, NativeError> {
        let mut readers = Vec::new();
        readers
            .try_reserve_exact(descriptors.len())
            .map_err(|_| NativeError::Io(io::Error::other("merge reader allocation failed")))?;

        let mut stream = Self {
            readers,
            heap: BinaryHeap::new(),
            heap_bytes: 0,
            outstanding_bytes: 0,
            pending_reader: None,
            metrics,
            input_paths: Vec::new(),
            cleanup_when_exhausted: false,
        };
        for (index, descriptor) in descriptors.iter().enumerate() {
            stream.readers.push(RunReader::open(&descriptor.path)?);
            stream.refill(index)?;
        }
        // Only assume cleanup responsibility after every reader has opened successfully.
        stream.input_paths = descriptors.iter().map(|d| d.path.clone()).collect();
        stream.cleanup_when_exhausted = cleanup_when_exhausted;
        Ok(stream)
    }
}
