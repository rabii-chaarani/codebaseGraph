use super::{ByteSource, SpanReader, ValidationIssue};

impl<S: ByteSource + ?Sized> SpanReader<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation) fn next(
        &mut self,
    ) -> Result<Option<u8>, ValidationIssue> {
        if self.at == self.filled {
            let len = (self.end - self.offset).min(256) as usize;
            if len == 0 {
                return Ok(None);
            }
            self.filled = self.source.read_at(self.offset, &mut self.bytes[..len])?;
            self.at = 0;
            if self.filled == 0 || self.filled > len {
                return Err(ValidationIssue::InvalidSpan);
            }
            self.offset += self.filled as u64;
        }
        let byte = self.bytes[self.at];
        self.at += 1;
        Ok(Some(byte))
    }
    pub(in crate::storage::maintenance::inspection::validation) fn required(
        &mut self,
    ) -> Result<u8, ValidationIssue> {
        self.next()?.ok_or(ValidationIssue::InvalidSpan)
    }
}
