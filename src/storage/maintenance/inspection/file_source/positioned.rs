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
        #[cfg(any(unix, windows))]
        {
            super::positioned(self.file, offset, out)
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = (offset, out);
            Err(ValidationIssue::Schema)
        }
    }
}
