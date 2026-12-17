use super::*;
impl Write for FallibleBuffer {
    fn write(&mut self, source: &[u8]) -> io::Result<usize> {
        self.bytes
            .try_reserve(source.len())
            .map_err(|_| io::Error::other("record allocation failed"))?;
        self.bytes.extend_from_slice(source);
        Ok(source.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
