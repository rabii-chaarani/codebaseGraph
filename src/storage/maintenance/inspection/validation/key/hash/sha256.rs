use super::super::{
    decoder::{paired_bytes, Input},
    KeyBytes,
};
use crate::storage::maintenance::inspection::validation::CleanupMemory;
use crate::storage::maintenance::inspection::validation::{
    ByteSource, KeyEncoding, Span, ValidationIssue,
};

use sha2::{Digest, Sha256};

/// Domain separation and decoded bytes are shared across encodings. A digest
/// is an accelerator only; callers still compare complete exact key streams.
pub(crate) fn key_stream_hash<S: ByteSource + ?Sized>(
    source: &S,
    span: Span,
    encoding: KeyEncoding,
    domain: u64,
    memory: &CleanupMemory,
) -> Result<[u8; 32], ValidationIssue> {
    let floor = paired_bytes::<S>()
        .and_then(|n| n.checked_add(std::mem::size_of::<Sha256>()))
        .and_then(|n| n.checked_add(128))
        .ok_or(ValidationIssue::Overflow)?;
    let _reservation = memory.reserve(floor)?;
    hash(Input::read(source, span, encoding)?, domain)
}

fn hash(mut reader: impl KeyBytes, domain: u64) -> Result<[u8; 32], ValidationIssue> {
    let mut hash = Sha256::new();
    hash.update(domain.to_le_bytes());
    while let Some(byte) = reader.next_key_byte()? {
        hash.update([byte]);
    }
    Ok(hash.finalize().into())
}
