use super::WorkspaceOutputFile;
use sha2::Digest;
use std::io::{self, Write};

impl Write for WorkspaceOutputFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self.file.write(bytes)?;
        self.hash.update(&bytes[..count]);
        self.accepted = self.accepted.and_then(|old| old.checked_add(count as u64));
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
