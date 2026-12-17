use super::*;
impl<T: SpillRecord> SortedSpool<T> {
    pub(in crate::staging_writer) fn new(
        root: &Path,
        prefix: &str,
        chunk_limit: usize,
        metrics: SpillMetrics,
    ) -> Result<Self, NativeError> {
        if chunk_limit == 0 {
            return Err(NativeError::InvalidInput(
                "spill chunk target must be positive".into(),
            ));
        }
        Ok(Self {
            root: root.to_path_buf(),
            prefix: prefix.to_string(),
            chunk_limit,
            buffered: Vec::new(),
            buffered_bytes: 0,
            runs: Vec::new(),
            next_run: 0,
            metrics,
            marker: PhantomData,
        })
    }

    pub(in crate::staging_writer) fn finish(mut self) -> Result<SortedStream<T>, NativeError> {
        self.flush()?;
        let mut runs = std::mem::take(&mut self.runs);
        while runs.len() > MAX_MERGE_FAN_IN {
            runs = self.merge_level(runs)?;
        }
        SortedStream::open(&runs, self.metrics.clone(), true)
    }
}
impl<T: SpillRecord> Drop for SortedSpool<T> {
    fn drop(&mut self) {
        if self.buffered_bytes > 0 {
            self.metrics.release_live(self.buffered_bytes);
            self.buffered_bytes = 0;
        }
    }
}
