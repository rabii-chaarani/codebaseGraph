use super::{open_cache, CacheKeySource};
use crate::storage::maintenance::legacy::association::{
    validation_error, ByteSource, FileSource, ValidationIssue,
};

impl ByteSource for CacheKeySource<'_> {
    fn len(&self) -> u64 {
        self.stamp.len()
    }
    fn read_at(&self, offset: u64, bytes: &mut [u8]) -> Result<usize, ValidationIssue> {
        let file = open_cache(self.root, self.key, self.backup).map_err(validation_error)?;
        self.stamp
            .recheck(&file)
            .map_err(|_| ValidationIssue::Schema)?;
        let source = FileSource {
            file: &file,
            len: self.stamp.len(),
        };
        let read = source.read_at(offset, bytes)?;
        self.stamp
            .recheck(&file)
            .map_err(|_| ValidationIssue::Schema)?;
        Ok(read)
    }
}
