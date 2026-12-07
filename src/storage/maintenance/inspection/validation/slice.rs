use crate::storage::maintenance::inspection::validation::{ByteSource, ValidationIssue};

impl ByteSource for [u8] {
    fn len(&self) -> u64 {
        self.len() as u64
    }
    fn read_at(&self, offset: u64, output: &mut [u8]) -> Result<usize, ValidationIssue> {
        let offset = usize::try_from(offset).map_err(|_| ValidationIssue::InvalidSpan)?;
        let source = self.get(offset..).ok_or(ValidationIssue::InvalidSpan)?;
        let count = source.len().min(output.len());
        output[..count].copy_from_slice(&source[..count]);
        Ok(count)
    }
}
