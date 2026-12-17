use super::*;
impl OccurrenceSorter {
    pub(super) fn new(root: &Path, chunk_limit: usize) -> Result<Self, NativeError> {
        if chunk_limit == 0 {
            return Err(NativeError::InvalidInput(
                "search chunk target must be positive".into(),
            ));
        }
        Ok(Self {
            root: root.to_path_buf(),
            chunk_limit,
            buffered: Vec::new(),
            buffered_term_bytes: 0,
            buffered_bytes: 0,
            runs: Vec::new(),
            next_run: 0,
            spill_bytes: 0,
            high_water_bytes: 0,
        })
    }

    pub(super) fn push(&mut self, occurrence: Occurrence) -> Result<(), NativeError> {
        let term_bytes = occurrence.term.capacity();
        let projected_bytes = self
            .buffered_bytes
            .checked_add(std::mem::size_of::<Occurrence>())
            .and_then(|bytes| bytes.checked_add(term_bytes))
            .ok_or_else(|| NativeError::InvalidInput("search occurrence size overflow".into()))?;
        if !self.buffered.is_empty() && projected_bytes > self.chunk_limit {
            self.flush()?;
        }
        self.append(occurrence, term_bytes)?;
        if self.buffered_bytes >= self.chunk_limit {
            self.flush()?;
        }
        Ok(())
    }
}
