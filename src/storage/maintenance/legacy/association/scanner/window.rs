use crate::storage::maintenance::inspection::validation::ByteSource;
use crate::storage::maintenance::legacy::association::FileSource;
use crate::storage::maintenance::legacy::association::Window;
use std::io;
use std::io::Read;

impl Read for Window<'_> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if self.prefix && !b.is_empty() {
            self.prefix = false;
            b[0] = b'{';
            return Ok(1);
        }
        let n = (self.end - self.at).min(b.len() as u64) as usize;
        let source = FileSource {
            file: self.file,
            len: self.end,
        };
        let n = source
            .read_at(self.at, &mut b[..n])
            .map_err(|_| io::ErrorKind::InvalidData)?;
        self.at += n as u64;
        Ok(n)
    }
}
