use super::*;
impl OccurrenceSorter {
    pub(super) fn append(
        &mut self,
        occurrence: Occurrence,
        term_bytes: usize,
    ) -> Result<(), NativeError> {
        self.buffered.try_reserve_exact(1).map_err(|error| {
            NativeError::Io(std::io::Error::other(format!(
                "search occurrence allocation failed: {error}"
            )))
        })?;
        self.buffered_term_bytes = self
            .buffered_term_bytes
            .checked_add(term_bytes)
            .ok_or_else(|| NativeError::InvalidInput("search occurrence size overflow".into()))?;
        self.buffered.push(occurrence);
        self.buffered_bytes = self
            .buffered
            .capacity()
            .saturating_mul(std::mem::size_of::<Occurrence>())
            .saturating_add(self.buffered_term_bytes);
        self.high_water_bytes = self.high_water_bytes.max(self.buffered_bytes);
        Ok(())
    }
}
