//! Pinned grammar and parser defaults shared by syntax readers and writers.
use super::{grammar_node_types, LanguageProfile, NativeError};
use sha2::{Digest, Sha256};
pub(crate) fn compiled(p: &LanguageProfile) -> Result<[u8; 32], NativeError> {
    let nodes = grammar_node_types(p)
        .ok_or_else(|| NativeError::Unsupported("unsupported syntax grammar".into()))?;
    let mut h = Sha256::new();
    for part in ["syntax-v6/default", &p.language, &p.grammar_version, nodes] {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    }
    Ok(h.finalize().into())
}
