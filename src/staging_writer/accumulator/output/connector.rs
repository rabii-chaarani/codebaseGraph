use super::*;
impl ConnectorSink {
    pub(in crate::staging_writer::accumulator) fn new(
        staging_dir: &Path,
        chunk_limit: usize,
        metrics: SpillMetrics,
    ) -> Self {
        Self {
            staging_dir: staging_dir.to_path_buf(),
            chunk_limit,
            metrics,
            current_group: None,
            chunk_index: 0,
            writer: None,
            current_bytes: 0,
            rows_in_chunk: 0,
            copy_statements: Vec::new(),
            row_count: 0,
        }
    }

    pub(in crate::staging_writer::accumulator) fn push(
        &mut self,
        connector: &ConnectorRecord,
    ) -> Result<(), NativeError> {
        let group = (
            connector.relation.clone(),
            connector.side,
            connector.from_type.clone(),
            connector.to_type.clone(),
        );
        if self.current_group.as_ref() != Some(&group) {
            self.close_chunk()?;
            self.current_group = Some(group);
            self.chunk_index = 0;
            self.open_chunk()?;
        }

        let encoded = csv::encode(connector)?;
        let _charge = self.metrics.charge(encoded.capacity());
        self.rotate(encoded.len())?;
        self.append(&encoded)
    }
    pub(in crate::staging_writer::accumulator) fn finish(
        mut self,
    ) -> Result<(Vec<String>, usize), NativeError> {
        self.close_chunk()?;
        Ok((self.copy_statements, self.row_count))
    }
}
