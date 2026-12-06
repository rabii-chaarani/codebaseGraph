use super::WorkspaceControlFile;
use sha2::Digest;
use std::io::{self, Write};

impl Write for WorkspaceControlFile {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(fresh) => fresh.file().write(bytes),
            Self::Tracked(control) => {
                let count = control.fresh.file().write(bytes)?;
                control.hash.update(&bytes[..count]);
                control.accepted = control
                    .accepted
                    .and_then(|len| len.checked_add(count as u64));
                Ok(count)
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        let mut file = match self {
            Self::Plain(fresh) => fresh.file(),
            Self::Tracked(control) => control.fresh.file(),
        };
        file.flush()
    }
}
