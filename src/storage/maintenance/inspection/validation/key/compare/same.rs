use super::super::decoder::json::Decoded;
use super::complete::compare_complete;
use crate::storage::maintenance::inspection::validation::CleanupMemory;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};
use std::cmp::Ordering;

pub(in crate::storage::maintenance::inspection::validation) fn compare<S: ByteSource + ?Sized>(
    source: &S,
    a: Span,
    b: Span,
) -> Result<Ordering, ValidationIssue> {
    compare_complete(Decoded::new(source, a)?, Decoded::new(source, b)?)
}

/// Exact decoded bytes across independently bound sources. Digest equality is
/// never substituted for equality; long strings stream through fixed buffers.
pub(crate) fn compare_decoded_spans<A: ByteSource + ?Sized, B: ByteSource + ?Sized>(
    left: &A,
    left_span: Span,
    right: &B,
    right_span: Span,
    memory: &CleanupMemory,
) -> Result<Ordering, ValidationIssue> {
    let bytes = std::mem::size_of::<Decoded<'_, A>>()
        .checked_add(std::mem::size_of::<Decoded<'_, B>>())
        .and_then(|n| n.checked_add(128))
        .ok_or(ValidationIssue::Overflow)?;
    let _floor = memory.reserve(bytes)?;
    compare_complete(
        Decoded::new(left, left_span)?,
        Decoded::new(right, right_span)?,
    )
}
