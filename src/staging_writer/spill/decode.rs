use super::*;
impl<T: DeserializeOwned> RecordFileReader<T> {
    pub(in crate::staging_writer) fn open(path: &Path) -> Result<Self, NativeError> {
        Ok(Self {
            reader: RunReader::open(path)?,
            marker: PhantomData,
        })
    }

    pub(in crate::staging_writer) fn next(&mut self) -> Result<Option<T>, NativeError> {
        self.reader
            .read_record()?
            .map(|encoded| serde_json::from_slice(&encoded).map_err(NativeError::from))
            .transpose()
    }
}
