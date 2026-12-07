use super::{ByteSource, CleanupMemory, NativeUnknown, Span, TokenKind};
use crate::storage::maintenance::inspection::validation::compare_native_json;
use std::cmp::Ordering;

pub(super) fn capture(
    kind: TokenKind,
    span: Span,
    previous: Option<Span>,
) -> Result<Span, NativeUnknown> {
    if previous.is_some() || !matches!(kind, TokenKind::String { key: false, .. }) {
        return Err(NativeUnknown::UnsupportedLayout);
    }
    Ok(span)
}

pub(super) fn is_key(
    source: &impl ByteSource,
    span: Span,
    memory: &CleanupMemory,
) -> Result<bool, NativeUnknown> {
    let name = b"canonical_key".as_slice();
    let name_span = Span {
        start: 0,
        end: name.len() as u64,
    };
    Ok(compare_native_json(name, name_span, source, span, memory)? == Ordering::Equal)
}
