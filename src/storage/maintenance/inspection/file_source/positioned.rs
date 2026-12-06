use super::FileSource;
use {
    crate::storage::maintenance::inspection::validation::ByteSource,
    crate::storage::maintenance::inspection::validation::ValidationIssue,
};

impl ByteSource for FileSource<'_> {
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&self, offset: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            self.file
                .read_at(out, offset)
                .map_err(|e| ValidationIssue::Io(e.kind()))
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            self.file
                .seek_read(out, offset)
                .map_err(|e| ValidationIssue::Io(e.kind()))
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (offset, out);
            Err(ValidationIssue::Schema)
        }
    }
}
