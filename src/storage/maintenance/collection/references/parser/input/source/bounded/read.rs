use super::Input;
use crate::storage::maintenance::inspection::validation::ByteSource;
use std::io::{self, Read};

impl Read for Input<'_> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let n = usize::try_from((self.end - self.offset).min(out.len() as u64))
            .map_err(|_| io::ErrorKind::InvalidData)?;
        let n = self
            .source
            .read_at(self.offset, &mut out[..n])
            .map_err(|_| io::ErrorKind::InvalidData)?;
        self.offset += n as u64;
        Ok(n)
    }
}
