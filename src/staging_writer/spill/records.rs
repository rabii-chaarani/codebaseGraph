use super::*;
impl<T: Serialize> RecordFileWriter<T> {
    pub(in crate::staging_writer) fn create(
        path: &Path,
        metrics: SpillMetrics,
    ) -> Result<Self, NativeError> {
        if let Some(parent) = path.parent() {
            create_staging_directory(parent)?;
        }
        Ok(Self {
            writer: BufWriter::new(StagingOutputFile::create(path)?),
            metrics,
            marker: PhantomData,
        })
    }

    pub(in crate::staging_writer) fn push(&mut self, record: &T) -> Result<(), NativeError> {
        let encoded = encode_record(record)?;
        write_encoded(&mut self.writer, &encoded, &self.metrics)
    }

    pub(in crate::staging_writer) fn finish(self) -> Result<(), NativeError> {
        finish_output(self.writer)
    }
}
