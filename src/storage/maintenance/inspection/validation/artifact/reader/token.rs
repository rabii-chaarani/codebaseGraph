use super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, JsonToken, TokenKind, ValidationIssue,
};

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn token(
        &mut self,
    ) -> Result<JsonToken, ValidationIssue> {
        self.peeked.take().map(Ok).unwrap_or_else(|| {
            self.reader
                .next_token()
                .map_err(ValidationIssue::from)?
                .ok_or(ValidationIssue::Schema)
        })
    }
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn peek(
        &mut self,
    ) -> Result<JsonToken, ValidationIssue> {
        if self.peeked.is_none() {
            self.peeked = Some(self.reader.next_token()?.ok_or(ValidationIssue::Schema)?);
        }
        Ok(self.peeked.unwrap())
    }
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn expect(
        &mut self,
        kind: TokenKind,
    ) -> Result<JsonToken, ValidationIssue> {
        let t = self.token()?;
        if t.kind != kind {
            return Err(ValidationIssue::Schema);
        }
        Ok(t)
    }
}
