use crate::storage::maintenance::inspection::validation::ByteSource;

use super::SourceReader;
use std::io::{self, Read};

impl<S: ByteSource + ?Sized> Read for SourceReader<'_, S> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let n = self
            .source
            .read_at(self.offset, output)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        self.offset = self
            .offset
            .checked_add(n as u64)
            .ok_or(io::ErrorKind::InvalidData)?;
        Ok(n)
    }
}
