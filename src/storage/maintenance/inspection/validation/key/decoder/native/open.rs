use super::{ByteSource, NativeUtf8, Span, SpanReader, ValidationIssue};

impl<'a, S: ByteSource + ?Sized> NativeUtf8<'a, S> {
    pub(in crate::storage::maintenance::inspection::validation::key) fn new(
        source: &'a S,
        span: Span,
    ) -> Result<Self, ValidationIssue> {
        Ok(Self {
            raw: SpanReader::new(source, span)?,
            carry: [0; 4],
            at: 0,
            filled: 0,
        })
    }
}
