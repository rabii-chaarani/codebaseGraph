use super::*;
fn write_posting(
    writer: &mut impl Write,
    document_id: u64,
    term_frequency: u32,
) -> Result<(), NativeError> {
    write_u64(writer, document_id)?;
    write_u32(writer, term_frequency)?;
    Ok(())
}

impl PostingState {
    pub(super) fn finish_document(&mut self, writer: &mut impl Write) -> Result<(), NativeError> {
        write_posting(writer, self.document, self.frequency)?;
        self.documents = self.documents.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("search document frequency overflow".into())
        })?;
        Ok(())
    }
    pub(super) fn finish_term(
        &mut self,
        lexicon: &mut impl Write,
        postings: &mut impl Write,
    ) -> Result<(), NativeError> {
        self.finish_document(postings)?;
        write_lexicon_entry(
            lexicon,
            &LexiconEntry {
                term: self.term.take().unwrap_or_default(),
                postings_offset: self.offset,
                document_frequency: self.documents,
            },
        )?;
        self.count = self
            .count
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("search term count overflow".into()))?;
        Ok(())
    }
}
