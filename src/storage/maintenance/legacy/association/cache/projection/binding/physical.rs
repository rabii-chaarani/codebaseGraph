use super::super::LegacyIssue;
use super::{Binding, FileSource};
impl Binding<'_> {
    pub(in crate::storage::maintenance::legacy::association::cache::projection) fn physical(
        &self,
    ) -> FileSource<'_> {
        FileSource {
            file: self.file,
            len: self.stamp.len(),
        }
    }

    pub(in crate::storage::maintenance::legacy::association::cache::projection) fn physical_digest(
        &self,
        json_digest: [u8; 32],
        compressed: bool,
        cancel: &dyn Fn() -> bool,
    ) -> Result<[u8; 32], LegacyIssue> {
        use crate::storage::maintenance::legacy::association::{file_digest, fixed};
        if compressed {
            return file_digest(self.file, self.stamp, cancel);
        }
        self.stamp.recheck(self.file).map_err(fixed)?;
        Ok(json_digest)
    }
}
