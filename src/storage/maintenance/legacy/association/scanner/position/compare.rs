use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::inspection::validation;
use crate::storage::maintenance::inspection::validation::ByteSource;
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Slice;
use std::cmp::Ordering;

pub(in crate::storage::maintenance::legacy::association) fn same_json(
    source: &dyn ByteSource,
    a: Span,
    b: Span,
    memory: &CleanupMemory,
) -> Result<bool, LegacyIssue> {
    Ok(validation::compare_decoded_spans(source, a, source, b, memory)? == Ordering::Equal)
}
pub(in crate::storage::maintenance::legacy::association) fn json_literal(
    source: &dyn ByteSource,
    a: Span,
    literal: &[u8],
    memory: &CleanupMemory,
) -> Result<bool, LegacyIssue> {
    let right = Slice(literal);
    Ok(validation::compare_native_json(
        &right,
        Span {
            start: 0,
            end: literal.len() as u64,
        },
        source,
        a,
        memory,
    )? == Ordering::Equal)
}
