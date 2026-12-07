use super::Witnesses;
use crate::storage::maintenance::legacy::association::{
    validation, CleanupMemory, KeyEncoding, ValidationIssue, WitnessKey,
};

pub(super) fn hash(
    held: &Witnesses<'_>,
    key: WitnessKey,
    domain: u64,
    memory: &CleanupMemory,
) -> Result<[u8; 32], ValidationIssue> {
    held.with_key(key, memory, |source, span, encoding| {
        validation::key_stream_hash(source, span, encoding, domain, memory)
    })
}

pub(super) fn empty(
    held: &Witnesses<'_>,
    key: WitnessKey,
    memory: &CleanupMemory,
) -> Result<bool, ValidationIssue> {
    held.with_key(key, memory, |source, span, encoding| {
        validation::key_stream_hash(source, span, encoding, 0, memory)?;
        Ok(span.end - span.start
            == match encoding {
                KeyEncoding::NativeUtf8 => 0,
                KeyEncoding::JsonDecoded => 2,
            })
    })
}
