use super::super::read_exact_at;
use super::{ByteSource, NativeUnknown, Span};

pub(super) fn compare<S: ByteSource + ?Sized>(
    source: &S,
    start: u64,
    span: Span,
) -> Result<bool, NativeUnknown> {
    for index in 0..span.end - span.start {
        let mut actual = [0];
        let mut expected = [0];
        read_exact_at(source, start + index, &mut actual)?;
        read_exact_at(source, span.start + index, &mut expected)?;
        if actual != expected {
            return Ok(false);
        }
    }
    Ok(true)
}
