use super::*;
impl ConnectorSink {
    pub(super) fn open_chunk(&mut self) -> Result<(), NativeError> {
        let (relation, side, from_type, to_type) =
            self.current_group.as_ref().ok_or_else(|| {
                NativeError::InvalidInput("staging connector group is not selected".to_string())
            })?;

        let connector_table = table(*side, relation);
        let stem = format!(
            "{}__{}__{}",
            stage_file_stem(&connector_table),
            stage_file_stem(from_type),
            stage_file_stem(to_type)
        );
        let path = chunked_output_path(&self.staging_dir, &stem, "csv", self.chunk_index);
        let mut writer = BufWriter::new(StagingOutputFile::create(&path)?);
        writer.write_all(CONNECTOR_HEADER)?;
        self.copy_statements.push(format!(
            "COPY `{}` FROM \"{}\" (header=true, from=\"{}\", to=\"{}\");",
            connector_table,
            copy_path(&path),
            from_type,
            to_type
        ));
        self.writer = Some(writer);
        self.current_bytes = CONNECTOR_HEADER.len();
        self.rows_in_chunk = 0;
        Ok(())
    }

    pub(super) fn close_chunk(&mut self) -> Result<(), NativeError> {
        if let Some(writer) = self.writer.take() {
            finish_output(writer)?;
        }
        self.current_bytes = 0;
        self.rows_in_chunk = 0;
        Ok(())
    }
}
fn table(side: EndpointSide, relation: &str) -> String {
    match side {
        EndpointSide::Source => format!("FROM_{relation}"),
        EndpointSide::Target => format!("TO_{relation}"),
    }
}
