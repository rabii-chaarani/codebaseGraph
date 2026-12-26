mod canonical;

use super::super::super::{CleanupMemory, Span, ValidationIssue};
use super::{derived_id, Slice};
use crate::storage::maintenance::inspection::validation::KeyEncoding;

pub(in crate::storage::maintenance::legacy::staging::association) fn support_id(
    source: &[u8],
    target: &[u8],
    kind: &[u8],
    memory: &CleanupMemory,
) -> Result<([u8; 64], usize), ValidationIssue> {
    let mut bytes = [0; 256];
    let size = canonical::contains(&mut bytes, source, target, kind)?;
    derived_id(
        &Slice(&bytes[..size]),
        Span {
            start: 0,
            end: size as u64,
        },
        KeyEncoding::NativeUtf8,
        b"edge",
        memory,
    )
}
