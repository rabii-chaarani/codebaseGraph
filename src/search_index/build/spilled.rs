use super::*;
impl OccurrenceSorter {
    pub(super) fn account(&mut self, path: &Path) -> Result<(), NativeError> {
        self.spill_bytes = self
            .spill_bytes
            .checked_add(fs::metadata(path)?.len())
            .ok_or_else(|| {
                NativeError::InvalidInput("search spill byte count overflow".to_string())
            })?;
        Ok(())
    }
}
pub(super) fn write_run(path: &Path, buffer: &[Occurrence]) -> Result<(), NativeError> {
    let mut writer = BufWriter::new(File::create(path)?);
    write_magic(&mut writer, OCCURRENCES_MAGIC)?;
    for occurrence in buffer {
        write_occurrence(&mut writer, occurrence)?;
    }
    writer.flush()?;
    drop(writer);
    Ok(())
}
