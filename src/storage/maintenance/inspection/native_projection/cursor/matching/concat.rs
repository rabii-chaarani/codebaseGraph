use super::{ByteSource, CatalogCursor, NativeUnknown, Span};

mod equal;

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super::super) fn concat_matches(
        &self,
        span: Span,
        prefix: &[u8],
        middle: Span,
        suffix: &[u8],
    ) -> Result<bool, NativeUnknown> {
        let len = (prefix.len() as u64)
            .checked_add(middle.end - middle.start)
            .and_then(|n| n.checked_add(suffix.len() as u64))
            .ok_or(NativeUnknown::Overflow)?;
        if span.end - span.start != len {
            return Ok(false);
        }
        let start = span.start + prefix.len() as u64;
        let end = start + (middle.end - middle.start);
        let prefix_span = Span {
            start: span.start,
            end: start,
        };
        let suffix_span = Span {
            start: end,
            end: span.end,
        };
        if !self.matches(prefix_span, prefix)? || !self.matches(suffix_span, suffix)? {
            return Ok(false);
        }
        equal::compare(self.source, start, middle)
    }
}
