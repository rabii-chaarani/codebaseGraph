use crate::storage::maintenance::inspection::file_source;

use super::super::{ByteSource, ValidationIssue};
use super::Source;

impl ByteSource for Source<'_> {
    fn len(&self) -> u64 {
        self.len
    }

    fn read_at(&self, offset: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        if offset > self.len {
            return Err(ValidationIssue::InvalidSpan);
        }
        let count = usize::try_from((self.len - offset).min(out.len() as u64))
            .map_err(|_| ValidationIssue::Overflow)?;
        file_source::positioned(self.file, offset, &mut out[..count])
    }
}
