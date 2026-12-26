use super::*;
impl PostingCursor {
    pub(super) fn open(
        path: &Path,
        offset: u64,
        count: u32,
        idf: f64,
    ) -> Result<Self, NativeError> {
        let mut file = File::open(path)?;
        file.seek(SeekFrom::Start(offset))?;
        Ok(Self {
            file,
            remaining: count,
            idf,
        })
    }

    pub(super) fn next(&mut self) -> Result<Option<(u64, u32)>, NativeError> {
        if self.remaining == 0 {
            return Ok(None);
        }
        let document_id = read_u64(&mut self.file)?;
        let term_frequency = read_u32(&mut self.file)?;
        self.remaining -= 1;
        Ok(Some((document_id, term_frequency)))
    }
}
