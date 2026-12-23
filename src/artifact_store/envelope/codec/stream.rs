use super::*;
impl<R: BufRead> Read for Frame<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        let n = self.decoder.read(out).map_err(decoder_error)?;
        self.remaining = self.remaining.checked_sub(n as u64).ok_or_else(invalid)?;
        if n == 0 && self.remaining != 0 {
            return Err(invalid());
        }
        Ok(n)
    }
}

fn decoder_error(error: io::Error) -> io::Error {
    if matches!(
        error
            .get_ref()
            .and_then(|e| e.downcast_ref::<zstd_native::Error>()),
        Some(zstd_native::Error::OutputTooLarge)
    ) {
        return io::ErrorKind::OutOfMemory.into();
    }
    error
}
