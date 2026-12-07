use super::super::decoder::{paired_bytes, Input};
use crate::storage::maintenance::inspection::validation::CleanupMemory;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, KeyEncoding, Span, ValidationIssue,
};

mod block;
mod stream;

pub(super) use stream::hash;

/// Complete SHA1 of the strict decoded stream. Graph stable IDs use the first
/// ten digest bytes; the returned twenty bytes are never equality authority.
pub(crate) fn key_sha1_prefix20<S: ByteSource + ?Sized>(
    source: &S,
    span: Span,
    encoding: KeyEncoding,
    memory: &CleanupMemory,
) -> Result<[u8; 20], ValidationIssue> {
    let floor = paired_bytes::<S>()
        .and_then(|n| n.checked_add(768))
        .ok_or(ValidationIssue::Overflow)?;
    let _reservation = memory.reserve(floor)?;
    hash(Input::read(source, span, encoding)?)
}
