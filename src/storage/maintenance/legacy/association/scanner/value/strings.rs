use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::collection::json::TokenKind;
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::json_literal;
use crate::storage::maintenance::legacy::association::span;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Scanner;

impl<'a> Scanner<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn field(
        &self,
        t: JsonToken,
        fields: &[&str],
    ) -> Result<Option<usize>, LegacyIssue> {
        if !matches!(t.kind, TokenKind::String { key: true, .. }) {
            return Err(LegacyIssue::Unknown);
        }
        for (i, f) in fields.iter().enumerate() {
            if json_literal(self.source, span(t), f.as_bytes(), self.memory)? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }

    pub(in crate::storage::maintenance::legacy::association) fn string(
        &self,
        t: JsonToken,
    ) -> Result<Span, LegacyIssue> {
        if matches!(t.kind, TokenKind::String { key: false, .. }) {
            Ok(span(t))
        } else {
            Err(LegacyIssue::Unknown)
        }
    }
}
