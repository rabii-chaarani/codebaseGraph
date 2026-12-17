use super::*;
impl<T: SpillRecord> SortedSpool<T> {
    pub(super) fn merge_level(
        &mut self,
        runs: Vec<RunDescriptor>,
    ) -> Result<Vec<RunDescriptor>, NativeError> {
        let mut merged = Vec::new();
        for group in runs.chunks(MAX_MERGE_FAN_IN) {
            if group.len() == 1 {
                merged.push(group[0].clone());
            } else {
                let output = self.next_path("merge");
                merged.push(merge_run_group::<T>(group, &output, &self.metrics)?);
            }
        }
        Ok(merged)
    }

    pub(super) fn next_path(&mut self, kind: &str) -> PathBuf {
        let index = self.next_run;
        self.next_run = self.next_run.saturating_add(1);
        self.root
            .join(format!("{}-{kind}-{index:08}.bin", self.prefix))
    }
}
