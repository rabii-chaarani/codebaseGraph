use super::super::decoder::{json::Decoded, native::NativeUtf8};
use super::complete::compare_complete;
use crate::storage::maintenance::inspection::validation::CleanupMemory;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};
use std::cmp::Ordering;

/// Native spans address a LOGICAL UTF8 view, not compressed physical bytes.
/// Source/encoding/locator identity remains explicit and confers no origin.
pub(crate) fn compare_native_json<A: ByteSource + ?Sized, B: ByteSource + ?Sized>(
    native: &A,
    native_span: Span,
    json: &B,
    json_span: Span,
    memory: &CleanupMemory,
) -> Result<Ordering, ValidationIssue> {
    let floor = std::mem::size_of::<NativeUtf8<'_, A>>()
        .checked_add(std::mem::size_of::<Decoded<'_, B>>())
        .and_then(|n| n.checked_add(128))
        .ok_or(ValidationIssue::Overflow)?;
    let _reservation = memory.reserve(floor)?;
    compare_complete(
        NativeUtf8::new(native, native_span)?,
        Decoded::new(json, json_span)?,
    )
}
