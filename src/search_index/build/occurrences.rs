use super::*;

impl PostingState {
    pub(super) fn accept(
        &mut self,
        occurrence: Occurrence,
        lexicon: &mut impl Write,
        postings: &mut impl Write,
    ) -> Result<(), NativeError> {
        match self.term.as_deref() {
            None => self.term = Some(occurrence.term),
            Some(term) if term == occurrence.term && self.document == occurrence.document_id => {
                return self.repeat();
            }
            Some(term) if term == occurrence.term => self.finish_document(postings)?,
            Some(_) => {
                self.finish_term(lexicon, postings)?;
                self.advance(occurrence.term)?;
            }
        }
        self.document = occurrence.document_id;
        self.frequency = 1;
        Ok(())
    }
}
