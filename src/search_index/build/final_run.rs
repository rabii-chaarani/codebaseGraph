use super::*;
impl OccurrenceSorter {
    pub(super) fn final_run(&mut self) -> Result<PathBuf, NativeError> {
        if self.runs.len() == 1 {
            return Ok(self
                .runs
                .pop()
                .unwrap_or_else(|| self.root.join("unreachable.run")));
        }
        let path = self.root.join("occurrence-final.run");
        self.high_water_bytes = self
            .high_water_bytes
            .max(self.runs.len().saturating_mul(MERGE_READER_ACCOUNTED_BYTES));
        merge_occurrence_runs(&self.runs, &path)?;
        self.account(&path)?;
        for input in std::mem::take(&mut self.runs) {
            fs::remove_file(input)?;
        }
        Ok(path)
    }
}
