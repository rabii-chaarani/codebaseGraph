use super::super::utf8;
use super::{ByteSource, Decoded, ValidationIssue};

impl<S: ByteSource + ?Sized> Decoded<'_, S> {
    pub(super) fn finish(&mut self) -> Result<Option<u8>, ValidationIssue> {
        self.ended = true;
        if self.raw.next()?.is_some() {
            return Err(ValidationIssue::InvalidSpan);
        }
        Ok(None)
    }

    pub(super) fn raw_byte(&mut self, byte: u8) -> Result<u8, ValidationIssue> {
        if byte < 32 {
            return Err(ValidationIssue::NonProducer);
        }
        if byte >= 0x80 {
            self.filled = utf8::read(&mut self.raw, byte, &mut self.pending)?;
            self.at = 1;
        }
        Ok(byte)
    }
}
