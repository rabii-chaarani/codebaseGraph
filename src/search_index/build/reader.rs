use super::*;
impl OccurrenceReader {
    pub(super) fn open(path: &Path) -> Result<Self, NativeError> {
        let mut reader = BufReader::with_capacity(MERGE_READER_BUFFER_BYTES, File::open(path)?);
        read_magic(&mut reader, OCCURRENCES_MAGIC)?;
        Ok(Self { reader })
    }

    pub(super) fn next(&mut self) -> Result<Option<Occurrence>, NativeError> {
        let mut length_bytes = [0_u8; 4];
        let read = self.reader.read(&mut length_bytes[..1])?;
        if read == 0 {
            return Ok(None);
        }
        self.reader.read_exact(&mut length_bytes[1..])?;
        let length = u32::from_le_bytes(length_bytes) as usize;
        let term = codec::term(&mut self.reader, length)?;
        let mut document_bytes = [0_u8; 8];
        self.reader.read_exact(&mut document_bytes)?;
        Ok(Some(Occurrence {
            term,
            document_id: u64::from_le_bytes(document_bytes),
        }))
    }
}
