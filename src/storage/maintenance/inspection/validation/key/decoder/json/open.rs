use super::{ByteSource, Decoded, Span, SpanReader, ValidationIssue};

impl<'a, S: ByteSource + ?Sized> Decoded<'a, S> {
    pub(in crate::storage::maintenance::inspection::validation) fn new(
        source: &'a S,
        span: Span,
    ) -> Result<Self, ValidationIssue> {
        let mut raw = SpanReader::new(source, span)?;
        if raw.required()? != b'"' {
            return Err(ValidationIssue::InvalidSpan);
        }
        Ok(Self {
            raw,
            pending: [0; 4],
            at: 0,
            filled: 0,
            ended: false,
        })
    }
}
