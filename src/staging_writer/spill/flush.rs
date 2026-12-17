use super::*;
impl<T: SpillRecord> SortedSpool<T> {
    pub(super) fn flush(&mut self) -> Result<(), NativeError> {
        if self.buffered.is_empty() {
            return Ok(());
        }
        create_staging_directory(&self.root)?;
        self.buffered
            .sort_by(|left, right| left.key.cmp(&right.key));
        let path = self.next_path("run");
        let mut writer = BufWriter::new(StagingOutputFile::create(&path)?);
        for record in &self.buffered {
            write_encoded(&mut writer, &record.encoded, &self.metrics)?;
        }
        finish_output(writer)?;
        self.runs.push(RunDescriptor { path });
        let released_bytes = self.buffered_bytes;
        self.buffered = Vec::new();
        self.buffered_bytes = 0;
        self.metrics.release_live(released_bytes);
        Ok(())
    }
}
