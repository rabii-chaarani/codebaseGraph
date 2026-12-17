use super::*;
impl OccurrenceSorter {
    pub(super) fn finish(&mut self) -> Result<PathBuf, NativeError> {
        self.flush()?;
        if self.runs.is_empty() {
            let path = self.root.join("occurrence-empty.run");
            let mut writer = BufWriter::new(File::create(&path)?);
            write_magic(&mut writer, OCCURRENCES_MAGIC)?;
            writer.flush()?;
            self.runs.push(path);
        }

        let merge_fan_in = fan_in(self.chunk_limit);
        while self.runs.len() > merge_fan_in {
            self.reduce(merge_fan_in)?;
        }
        self.final_run()
    }
}
pub(super) fn fan_in(limit: usize) -> usize {
    (limit / MERGE_READER_ACCOUNTED_BYTES).clamp(2, MAX_MERGE_FAN_IN)
}
