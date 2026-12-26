use super::{escaped, ByteSource, Decoded, KeyBytes, ValidationIssue};

impl<S: ByteSource + ?Sized> Decoded<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation) fn next(
        &mut self,
    ) -> Result<Option<u8>, ValidationIssue> {
        if self.at < self.filled {
            let byte = self.pending[self.at];
            self.at += 1;
            return Ok(Some(byte));
        }
        if self.ended {
            return Ok(None);
        }
        match self.raw.required()? {
            b'"' => self.finish(),
            b'\\' => escaped::read(
                &mut self.raw,
                &mut self.pending,
                &mut self.at,
                &mut self.filled,
            )
            .map(Some),
            byte => self.raw_byte(byte).map(Some),
        }
    }
}

impl<S: ByteSource + ?Sized> KeyBytes for Decoded<'_, S> {
    fn next_key_byte(&mut self) -> Result<Option<u8>, ValidationIssue> {
        self.next()
    }
}
