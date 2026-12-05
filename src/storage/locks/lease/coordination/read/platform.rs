use super::{File, COORDINATION_HEADER_BYTES};
use std::io;

pub(super) fn read_header(
    file: &File,
    bytes: &mut [u8; COORDINATION_HEADER_BYTES],
) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(bytes, 0)?;
        Ok(true)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut read = 0;
        while read < bytes.len() {
            let count = file.seek_read(&mut bytes[read..], read as u64)?;
            if count == 0 {
                return Ok(false);
            }
            read += count;
        }
        Ok(true)
    }
    #[cfg(not(any(unix, windows)))]
    Ok(false)
}
