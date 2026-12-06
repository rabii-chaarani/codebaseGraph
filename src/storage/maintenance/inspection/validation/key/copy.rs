use super::{
    decoder::{paired_bytes, Input},
    KeyBytes,
};
use crate::storage::maintenance::inspection::validation::CleanupMemory;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, KeyEncoding, Span, ValidationIssue,
};

mod fixed;

/// Decode into caller-owned fixed storage. Oversized keys are fully validated
/// before Schema is returned; no truncated prefix can become a key witness.
pub(crate) fn copy_decoded_key<S: ByteSource + ?Sized>(
    source: &S,
    span: Span,
    encoding: KeyEncoding,
    out: &mut [u8],
    memory: &CleanupMemory,
) -> Result<usize, ValidationIssue> {
    let floor = paired_bytes::<S>()
        .and_then(|n| n.checked_add(128))
        .ok_or(ValidationIssue::Overflow)?;
    let _reservation = memory.reserve(floor)?;
    fixed::copy(Input::read(source, span, encoding)?, out)
}
