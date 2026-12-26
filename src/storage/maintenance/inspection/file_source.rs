mod positioned;

use std::fs::File;

/// A bounded positional view of an already-open file. The caller supplies its
/// observed length and retains any file identity or immutability evidence.
pub(in crate::storage::maintenance) struct FileSource<'a> {
    pub(in crate::storage::maintenance) file: &'a File,
    pub(in crate::storage::maintenance) len: u64,
}

use super::validation::ValidationIssue;

pub(in crate::storage::maintenance) fn positioned(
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
