// Fixed creation-generation header for persisted root cohort bindings. Native
// (device,inode) pairs can be recycled once all descriptors to a removed empty
// lock close; those numeric pairs alone do not identify a file's creation.
pub(crate) const COORDINATION_HEADER_BYTES: usize = 72;
const COORDINATION_HEADER_MAGIC: &[u8; 8] = b"CGCOOR02";
pub(crate) fn encode_coordination_incarnation(
    incarnation: [u8; 32],
) -> [u8; COORDINATION_HEADER_BYTES] {
    use sha2::{Digest, Sha256};
    let mut bytes = [0; COORDINATION_HEADER_BYTES];
    bytes[..8].copy_from_slice(COORDINATION_HEADER_MAGIC);
    bytes[8..40].copy_from_slice(&incarnation);
    let checksum = Sha256::digest(&bytes[..40]);
    bytes[40..].copy_from_slice(&checksum);
    bytes
}
pub(super) fn decode_coordination_incarnation(bytes: &[u8]) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    if bytes.len() != COORDINATION_HEADER_BYTES
        || &bytes[..8] != COORDINATION_HEADER_MAGIC
        || Sha256::digest(&bytes[..40]).as_slice() != &bytes[40..]
    {
        return None;
    }
    bytes[8..40].try_into().ok()
}
