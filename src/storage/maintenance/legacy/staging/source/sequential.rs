use super::super::ByteSource;
use super::Sequential;
use std::io::{self, Read};

impl Read for Sequential<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if (self.cancel)() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if self.prefix_array && !out.is_empty() {
            out[0] = b'[';
            self.prefix_array = false;
            return Ok(1);
        }
        let n = self
            .source
            .read_at(self.offset, out)
            .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
        self.offset = self
            .offset
            .checked_add(n as u64)
            .ok_or(io::ErrorKind::InvalidData)?;
        Ok(n)
    }
}
