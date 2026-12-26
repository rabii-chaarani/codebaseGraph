use super::super::super::{validation, ByteSource, CleanupMemory, Span, ValidationIssue};
use crate::storage::maintenance::inspection::validation::KeyEncoding;

pub(in crate::storage::maintenance::legacy::staging::association) fn derived_id(
    source: &dyn ByteSource,
    span: Span,
    encoding: KeyEncoding,
    prefix: &[u8],
    memory: &CleanupMemory,
) -> Result<([u8; 64], usize), ValidationIssue> {
    let sha = validation::key_sha1_prefix20(source, span, encoding, memory)?;
    if prefix.len() + 21 > 64 {
        return Err(ValidationIssue::Schema);
    }
    let mut bytes = [0; 64];
    bytes[..prefix.len()].copy_from_slice(prefix);
    bytes[prefix.len()] = b':';
    for (i, b) in sha[..10].iter().enumerate() {
        bytes[prefix.len() + 1 + i * 2] = b"0123456789abcdef"[(b >> 4) as usize];
        bytes[prefix.len() + 2 + i * 2] = b"0123456789abcdef"[(b & 15) as usize];
    }
    Ok((bytes, prefix.len() + 21))
}
