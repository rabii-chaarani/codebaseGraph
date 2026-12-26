use super::{ByteSource, Span, SpanReader, ValidationIssue};

impl<'a, S: ByteSource + ?Sized> SpanReader<'a, S> {
    pub(in crate::storage::maintenance::inspection::validation) fn new(
        source: &'a S,
        span: Span,
    ) -> Result<Self, ValidationIssue> {
        if span.start > span.end || span.end > source.len() {
            return Err(ValidationIssue::InvalidSpan);
        }
        Ok(Self {
            source,
            offset: span.start,
            end: span.end,
            bytes: [0; 256],
            at: 0,
            filled: 0,
        })
    }
}
