use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance::legacy::staging) fn extend_chain(
    chain: &mut [u8; 32],
    bytes: &[u8],
) {
    let mut hash = Sha256::new();
    hash.update(b"CGLegacyStagingRowChain01");
    hash.update(*chain);
    hash.update(bytes);
    *chain = hash.finalize().into();
}
pub(in crate::storage::maintenance::legacy::staging) fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}
pub(in crate::storage::maintenance::legacy::staging) fn finish(out: &mut [u8]) {
    let at = out.len() - 32;
    let digest = hash(&out[..at]);
    out[at..].copy_from_slice(&digest);
}
pub(in crate::storage::maintenance::legacy::staging) fn checked(bytes: &[u8]) -> bool {
    bytes.len() >= 32 && hash(&bytes[..bytes.len() - 32]) == bytes[bytes.len() - 32..]
}
