use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, JsonToken, NumberKind, Span, TokenKind, ValidationIssue,
};

mod raw;
mod typed;

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn number(
        &mut self,
        kind: NumberKind,
        nullable: bool,
    ) -> Result<Option<u64>, ValidationIssue> {
        if self.peek()?.kind == TokenKind::Null {
            self.token()?;
            if !nullable {
                self.facts.typed_numbers = false;
                self.facts.stable_numbers = false;
            }
            return Ok(None);
        }
        let t = self.expect(TokenKind::Number)?;
        let mut bytes = [0; 64];
        let len = self.read_number_bytes(t, kind, &mut bytes)?;
        if kind == NumberKind::U64 {
            return serde_json::from_slice(&bytes[..len])
                .map(Some)
                .map_err(|_| ValidationIssue::Numeric);
        }
        Ok(None)
    }
}
