use super::super::decoder::{paired_bytes, Input};
use super::complete::compare_complete;
use crate::storage::maintenance::inspection::validation::CleanupMemory;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, KeyEncoding, Span, ValidationIssue,
};
use std::cmp::Ordering;

/// Exact complete-key comparison for independently encoded/bound sources.
/// Ordering is returned only after both entire encodings validate.
pub(crate) fn compare_encoded_keys<A: ByteSource + ?Sized, B: ByteSource + ?Sized>(
    left: &A,
    left_span: Span,
    left_encoding: KeyEncoding,
    right: &B,
    right_span: Span,
    right_encoding: KeyEncoding,
    memory: &CleanupMemory,
) -> Result<Ordering, ValidationIssue> {
    let floor = charge::<A, B>()?;
    let _reservation = memory.reserve(floor)?;
    compare_complete(
        Input::read(left, left_span, left_encoding)?,
        Input::read(right, right_span, right_encoding)?,
    )
}

fn charge<A: ByteSource + ?Sized, B: ByteSource + ?Sized>() -> Result<usize, ValidationIssue> {
    paired_bytes::<A>()
        .and_then(|left| left.checked_add(paired_bytes::<B>()?))
        .and_then(|n| n.checked_add(128))
        .ok_or(ValidationIssue::Overflow)
}
