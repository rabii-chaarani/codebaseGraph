use crate::storage::maintenance::inspection::validation::ByteSource;
use crate::storage::maintenance::inspection::validation::ValidationIssue;
use crate::storage::maintenance::legacy::association::Slice;

impl ByteSource for Slice<'_> {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
    fn read_at(&self, o: u64, b: &mut [u8]) -> Result<usize, ValidationIssue> {
        self.0.read_at(o, b)
    }
}
