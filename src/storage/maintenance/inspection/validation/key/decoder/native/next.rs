use super::{utf8, ByteSource, KeyBytes, NativeUtf8, ValidationIssue};

impl<S: ByteSource + ?Sized> KeyBytes for NativeUtf8<'_, S> {
    fn next_key_byte(&mut self) -> Result<Option<u8>, ValidationIssue> {
        if self.at < self.filled {
            let byte = self.carry[self.at];
            self.at += 1;
            return Ok(Some(byte));
        }
        let Some(byte) = self.raw.next()? else {
            return Ok(None);
        };
        if byte >= 0x80 {
            self.filled = utf8::read(&mut self.raw, byte, &mut self.carry)?;
            self.at = 1;
        }
        Ok(Some(byte))
    }
}
