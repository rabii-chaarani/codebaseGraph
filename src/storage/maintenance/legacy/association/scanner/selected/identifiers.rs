use crate::storage::maintenance::legacy::association::{
    validation, ByteSource, CleanupMemory, KeyEncoding, LegacyIssue, Span,
};

pub(in crate::storage::maintenance::legacy::association) fn id_bytes(
    source: &dyn ByteSource,
    key: Span,
    encoding: KeyEncoding,
    prefix: &[u8],
    memory: &CleanupMemory,
) -> Result<([u8; 64], usize), LegacyIssue> {
    let hash = validation::key_sha1_prefix20(source, key, encoding, memory)?;
    let mut out = [0; 64];
    if prefix.len() + 21 > out.len() {
        return Err(LegacyIssue::Unknown);
    }
    out[..prefix.len()].copy_from_slice(prefix);
    out[prefix.len()] = b':';
    let digits = b"0123456789abcdef";
    for (i, b) in hash[..10].iter().enumerate() {
        out[prefix.len() + 1 + 2 * i] = digits[(b >> 4) as usize];
        out[prefix.len() + 2 + 2 * i] = digits[(b & 15) as usize];
    }
    Ok((out, prefix.len() + 21))
}
