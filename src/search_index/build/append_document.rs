use super::*;

impl Documents {
    pub(super) fn append(
        &mut self,
        document: &SearchDocument,
        length: u32,
    ) -> Result<(), NativeError> {
        let offset = write_document(&mut self.documents, document)?;
        write_u64(&mut self.document_offsets, offset)?;
        write_document_stat(
            &mut self.document_lengths,
            &DocumentStat {
                length,
                index_order: document.index_order,
                layer: document.layer,
            },
        )
    }
}
impl Counts {
    pub(super) fn add(&mut self, document_length: u32) -> Result<(), NativeError> {
        self.documents = self.documents.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("search document count overflow".to_string())
        })?;
        self.tokens = self
            .tokens
            .checked_add(document_length as u64)
            .ok_or_else(|| NativeError::InvalidInput("search token count overflow".to_string()))?;
        Ok(())
    }
}
