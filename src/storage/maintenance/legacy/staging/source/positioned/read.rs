use super::ValidationIssue;
use std::fs::File;

pub(super) fn positioned(
    file: &File,
    offset: u64,
    out: &mut [u8],
) -> Result<usize, ValidationIssue> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_at(out, offset)
            .map_err(|e| ValidationIssue::Io(e.kind()))
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        file.seek_read(out, offset)
            .map_err(|e| ValidationIssue::Io(e.kind()))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (file, offset, out);
        Err(ValidationIssue::Io(std::io::ErrorKind::Unsupported))
    }
}
