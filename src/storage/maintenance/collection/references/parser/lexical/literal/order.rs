use super::{
    compare_decoded_spans, span, JsonToken, Ordering, Parser, ReferenceIssue, Span, TokenKind,
};

impl Parser<'_> {
    pub(in crate::storage::maintenance::collection::references::parser) fn ordered(
        &self,
        t: JsonToken,
        previous: &mut Option<Span>,
    ) -> Result<(), ReferenceIssue> {
        if !matches!(t.kind, TokenKind::String { key: true, .. }) {
            return Err(ReferenceIssue::Unknown);
        }
        if let Some(p) = *previous {
            if compare_decoded_spans(self.source, p, self.source, span(t), self.memory)?
                != Ordering::Less
            {
                return Err(ReferenceIssue::Unknown);
            }
        }
        *previous = Some(span(t));
        Ok(())
    }
}
