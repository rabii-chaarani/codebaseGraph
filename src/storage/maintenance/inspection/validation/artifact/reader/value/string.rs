mod optional;

use super::super::Scanner;
use crate::storage::maintenance::inspection::validation::{
    producer_string, ByteSource, Span, TokenKind, ValidationIssue,
};

impl<S: ByteSource + ?Sized> Scanner<'_, S> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) fn string(
        &mut self,
    ) -> Result<Span, ValidationIssue> {
        self.text(false)
    }

    pub(in crate::storage::maintenance::inspection::validation::artifact) fn key(
        &mut self,
    ) -> Result<Span, ValidationIssue> {
        self.text(true)
    }

    fn text(&mut self, key: bool) -> Result<Span, ValidationIssue> {
        let token = self.token()?;
        if !matches!(token.kind, TokenKind::String { key: found, .. } if found == key) {
            return Err(ValidationIssue::Schema);
        }
        self.producer_span(token.start, token.end)
    }

    pub(in crate::storage::maintenance::inspection::validation::artifact) fn producer_span(
        &mut self,
        start: u64,
        end: u64,
    ) -> Result<Span, ValidationIssue> {
        let span = Span { start, end };
        self.facts.producer_tokens &= producer_string(self.source, span)?;
        Ok(span)
    }
}
