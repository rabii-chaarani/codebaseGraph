mod order;

use super::{JsonToken, Parser, ReferenceIssue, Span, TokenKind};
use crate::storage::maintenance::inspection::validation::compare_decoded_spans;
use std::cmp::Ordering;

pub(in crate::storage::maintenance::collection::references::parser) fn span(t: JsonToken) -> Span {
    Span {
        start: t.start,
        end: t.end,
    }
}

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser) fn equal(
        &self,
        t: JsonToken,
        literal: &[u8],
    ) -> Result<bool, ReferenceIssue> {
        Ok(compare_decoded_spans(
            self.source,
            span(t),
            literal,
            Span {
                start: 0,
                end: literal.len() as u64,
            },
            self.memory,
        )? == Ordering::Equal)
    }
    pub(in crate::storage::maintenance::collection::references::parser) fn field(
        &self,
        t: JsonToken,
        fields: &[&[u8]],
    ) -> Result<Option<usize>, ReferenceIssue> {
        if !matches!(t.kind, TokenKind::String { key: true, .. }) {
            return Err(ReferenceIssue::Unknown);
        }
        for (i, f) in fields.iter().enumerate() {
            if self.equal(t, f)? {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    pub(in crate::storage::maintenance::collection::references::parser) fn string(
        &self,
        t: JsonToken,
    ) -> Result<(), ReferenceIssue> {
        if matches!(t.kind, TokenKind::String { key: false, .. }) {
            Ok(())
        } else {
            Err(ReferenceIssue::Unknown)
        }
    }
}
