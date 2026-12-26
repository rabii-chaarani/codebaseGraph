use super::*;
impl RunReader {
    pub(super) fn open(path: &Path) -> Result<Self, NativeError> {
        Ok(Self {
            reader: BufReader::new(File::open(path)?),
        })
    }

    pub(super) fn read_record(&mut self) -> Result<Option<Vec<u8>>, NativeError> {
        let mut prefix = [0_u8; LENGTH_PREFIX_BYTES];
        let first = self.reader.read(&mut prefix[..1])?;
        if first == 0 {
            return Ok(None);
        }
        self.reader.read_exact(&mut prefix[1..])?;
        let length = u32::from_le_bytes(prefix) as usize;
        let mut encoded = Vec::new();
        encoded
            .try_reserve_exact(length)
            .map_err(|_| NativeError::Io(io::Error::other("spill record allocation failed")))?;
        encoded.resize(length, 0);
        self.reader.read_exact(&mut encoded)?;
        Ok(Some(encoded))
    }
}
