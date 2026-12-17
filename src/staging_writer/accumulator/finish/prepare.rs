use super::*;

impl StagingAccumulator {
    pub(super) fn prepare(&mut self) -> Result<SortedStream<RawRecord>, NativeError> {
        if let Some(error) = self.pending_error.take() {
            return Err(error);
        }
        create_staging_directory(&self.staging_dir)?;
        let raw_records = self.raw_records.take().ok_or_else(|| {
            NativeError::InvalidInput("staging record spool was not initialized".to_string())
        })?;
        raw_records.finish()
    }
    pub(super) fn spool<T: SpillRecord>(&self, name: &str) -> Result<SortedSpool<T>, NativeError> {
        SortedSpool::new(
            self.run_workspace.path(),
            name,
            self.chunk_limit,
            self.metrics.clone(),
        )
    }
    pub(super) fn json_table(&self) -> JsonTableSink {
        JsonTableSink::new(
            &self.staging_dir,
            self.output_chunk_limit,
            self.metrics.clone(),
        )
    }
}
