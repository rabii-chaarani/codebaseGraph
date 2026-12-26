use crate::storage::maintenance::inspection::validation::{
    ByteSource, Span, SpanReader, ValidationIssue,
};

pub(super) fn read<S: ByteSource + ?Sized>(
    source: &S,
    span: Span,
    output: &mut [u8; 64],
) -> Result<usize, ValidationIssue> {
    let len = usize::try_from(span.len()?).map_err(|_| ValidationIssue::Numeric)?;
    if len > 64 {
        return Err(ValidationIssue::Numeric);
    }
    let mut reader = SpanReader::new(source, span)?;
    for b in &mut output[..len] {
        *b = reader.required()?;
    }
    Ok(len)
}
