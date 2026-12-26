use super::*;
impl OccurrenceSorter {
    pub(super) fn reduce(&mut self, merge_fan_in: usize) -> Result<(), NativeError> {
        let previous = std::mem::take(&mut self.runs);
        let mut next = Vec::new();
        for group in previous.chunks(merge_fan_in) {
            if group.len() == 1 {
                next.push(group[0].clone());
                continue;
            }
            let path = self.root.join(format!("merge-{}.run", self.next_run));
            self.next_run = self.next_run.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("search merge run count overflow".to_string())
            })?;
            self.high_water_bytes = self
                .high_water_bytes
                .max(group.len().saturating_mul(MERGE_READER_ACCOUNTED_BYTES));
            merge_occurrence_runs(group, &path)?;
            self.account(&path)?;
            for input in group {
                fs::remove_file(input)?;
            }
            next.push(path);
        }
        self.runs = next;
        Ok(())
    }
}
