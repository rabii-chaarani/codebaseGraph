use crate::storage::maintenance::inspection::validation::{
    ByteSource, JsonToken, NumberKind, TokenKind, ValidationIssue,
};

use super::{frames, string, Scanner};

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(super) fn metadata_token(
        &mut self,
        frames: &mut frames::Nesting<'_>,
        token: JsonToken,
    ) -> Result<(), ValidationIssue> {
        match token.kind {
            TokenKind::ObjectStart | TokenKind::ArrayStart => frames.enter(token)?,
            TokenKind::ObjectEnd | TokenKind::ArrayEnd => frames.exit(),
            TokenKind::String { key, .. } => string::observe(self, frames, token, key)?,
            TokenKind::Number => {
                self.read_number_bytes(token, NumberKind::Value, &mut [0; 64])?;
            }
            _ => {}
        }
        Ok(())
    }
}
