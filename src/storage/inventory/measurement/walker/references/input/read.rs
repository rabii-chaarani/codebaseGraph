use super::{positional, Input};
use std::io::{self, Read};

impl Read for Input<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let count = positional::read(self.file, self.offset, output)?;
        self.offset = self
            .offset
            .checked_add(count as u64)
            .ok_or(io::ErrorKind::InvalidData)?;
        Ok(count)
    }
}
