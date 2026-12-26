use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{ByteSource, Decoded, ValidationIssue};

mod byte;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn hex_string(
        &mut self,
    ) -> Result<[u8; 32], ValidationIssue> {
        let span = self.string()?;
        let mut decoded = Decoded::new(self.source, span)?;
        let mut result = [0u8; 32];
        for b in &mut result {
            let value = byte::read(|| decoded.next())?;
            *b = value;
        }
        if decoded.next()?.is_some() {
            return Err(ValidationIssue::Schema);
        }
        Ok(result)
    }
}
