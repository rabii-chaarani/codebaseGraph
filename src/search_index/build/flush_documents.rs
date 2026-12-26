use super::*;
impl Documents {
    pub(super) fn finish(mut self) -> Result<(), NativeError> {
        self.documents.flush()?;
        self.document_offsets.flush()?;
        self.document_lengths.flush()?;
        Ok(())
    }
}
