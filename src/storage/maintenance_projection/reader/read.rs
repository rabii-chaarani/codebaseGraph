use super::SpanReader;
use std::io::{self, Read};

impl Read for SpanReader<'_> {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let len = usize::try_from((self.end - self.offset).min(output.len() as u64))
            .map_err(|_| io::ErrorKind::InvalidInput)?;
        if len == 0 {
            return Ok(0);
        }
        #[cfg(unix)]
        let read = {
            use std::os::unix::fs::FileExt;
            self.file.read_at(&mut output[..len], self.offset)?
        };
        #[cfg(windows)]
        let read = {
            use std::os::windows::fs::FileExt;
            let _ = self.file;
            self.independent
                .seek_read(&mut output[..len], self.offset)?
        };
        #[cfg(not(any(unix, windows)))]
        return Err(io::ErrorKind::Unsupported.into());
        self.offset += read as u64;
        Ok(read)
    }
}
