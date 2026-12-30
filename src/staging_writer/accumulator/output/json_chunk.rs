use super::*;
impl JsonTableSink {
    pub(super) fn open_chunk(&mut self) -> Result<(), NativeError> {
        let table = self.current_table.as_deref().ok_or_else(|| {
            NativeError::InvalidInput("staging JSON table is not selected".to_string())
        })?;
        let path = chunked_output_path(
            &self.staging_dir,
            &stage_file_stem(table),
            "json",
            self.chunk_index,
        );
        let mut writer = BufWriter::new(StagingOutputFile::create(&path)?);
        writer.write_all(b"[")?;
        self.copy_statements
            .push(format!("COPY `{}` FROM \"{}\";", table, copy_path(&path)));
        self.writer = Some(writer);
        self.first_row = true;
        self.current_bytes = 1;
        Ok(())
    }

    pub(super) fn close_chunk(&mut self) -> Result<(), NativeError> {
        if let Some(mut writer) = self.writer.take() {
            writer.write_all(b"]\n")?;
            self.inputs
                .push(crate::staging_writer::files::finish_tracked(writer)?);
        }
        self.current_bytes = 0;
        Ok(())
    }
}
