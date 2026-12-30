use super::*;
impl JsonTableSink {
    pub(in crate::staging_writer::accumulator) fn new(
        staging_dir: &Path,
        chunk_limit: usize,
        metrics: SpillMetrics,
    ) -> Self {
        Self {
            staging_dir: staging_dir.to_path_buf(),
            chunk_limit,
            metrics,
            inputs: Vec::new(),
            current_table: None,
            chunk_index: 0,
            writer: None,
            first_row: true,
            current_bytes: 0,
            copy_statements: Vec::new(),
            row_count: 0,
        }
    }

    pub(in crate::staging_writer::accumulator) fn push<T: Serialize>(
        &mut self,
        table: &str,
        row: &T,
    ) -> Result<(), NativeError> {
        let encoded = encode_record(row)?;
        let _charge = self.metrics.charge(encoded.capacity());
        if self.current_table.as_deref() != Some(table) {
            self.close_chunk()?;
            self.current_table = Some(table.to_string());
            self.chunk_index = 0;
            self.open_chunk()?;
        }

        self.append(&encoded)
    }
    #[cfg(test)]
    pub(in crate::staging_writer::accumulator) fn finish(self) -> SinkResult {
        self.finish_tracked().map(|(sql, rows, _)| (sql, rows))
    }
    pub(in crate::staging_writer::accumulator) fn finish_tracked(
        mut self,
    ) -> Result<
        (
            Vec<String>,
            usize,
            crate::staging_writer::result::JsonInputs,
        ),
        NativeError,
    > {
        self.close_chunk()?;
        Ok((self.copy_statements, self.row_count, self.inputs))
    }
}
