use super::{ByteSource, Decoded, Input, KeyEncoding, NativeUtf8, Span, ValidationIssue};

impl<'a, S: ByteSource + ?Sized> Input<'a, S> {
    pub(in crate::storage::maintenance::inspection::validation::key) fn read(
        source: &'a S,
        span: Span,
        encoding: KeyEncoding,
    ) -> Result<Self, ValidationIssue> {
        match encoding {
            KeyEncoding::NativeUtf8 => NativeUtf8::new(source, span).map(Self::Native),
            KeyEncoding::JsonDecoded => Decoded::new(source, span).map(Self::Json),
        }
    }
}
