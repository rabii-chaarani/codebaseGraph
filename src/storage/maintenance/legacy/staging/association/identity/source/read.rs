use super::super::super::super::{ByteSource, ValidationIssue};
use super::Slice;

impl ByteSource for Slice<'_> {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
    fn read_at(&self, offset: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        self.0.read_at(offset, out)
    }
}
