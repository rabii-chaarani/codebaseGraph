use super::*;
impl OccurrenceSorter {
    pub(super) fn flush(&mut self) -> Result<(), NativeError> {
        if self.buffered.is_empty() {
            return Ok(());
        }
        self.buffered.sort();
        let path = self.root.join(format!("occurrence-{}.run", self.next_run));
        self.next_run = self.next_run.checked_add(1).ok_or_else(|| {
            NativeError::InvalidInput("search occurrence run count overflow".to_string())
        })?;

        spilled::write_run(&path, &self.buffered)?;
        self.account(&path)?;
        self.runs.push(path);
        self.buffered.clear();
        self.buffered_term_bytes = 0;
        self.buffered_bytes = self
            .buffered
            .capacity()
            .saturating_mul(std::mem::size_of::<Occurrence>());
        Ok(())
    }
}
