use super::*;
impl PostingState {
    pub(super) fn repeat(&mut self) -> Result<(), NativeError> {
        self.frequency = self
            .frequency
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("search term frequency overflow".into()))?;
        Ok(())
    }
    pub(super) fn advance(&mut self, term: String) -> Result<(), NativeError> {
        self.offset = self
            .offset
            .checked_add(self.documents as u64 * crate::search_index::model::POSTING_BYTES)
            .ok_or_else(|| NativeError::InvalidInput("search postings offset overflow".into()))?;
        self.term = Some(term);
        self.documents = 0;
        Ok(())
    }
}
