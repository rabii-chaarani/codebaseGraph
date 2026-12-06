use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance::collection::journal) fn read_u64(
    bytes: &[u8; 512],
    offset: usize,
) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

pub(in crate::storage::maintenance::collection::journal) fn read_identity(
    bytes: &[u8; 512],
    offset: usize,
) -> FileIdentity {
    FileIdentity::from_fixed_words(read_u64(bytes, offset), read_u64(bytes, offset + 8))
}

pub(in crate::storage::maintenance::collection::journal) fn write_identity(
    bytes: &mut [u8; 512],
    offset: usize,
    id: FileIdentity,
) {
    let (volume, inode) = id.fixed_words();
    bytes[offset..offset + 8].copy_from_slice(&volume.to_le_bytes());
    bytes[offset + 8..offset + 16].copy_from_slice(&inode.to_le_bytes());
}

pub(in crate::storage::maintenance::collection::journal) fn seal(bytes: &mut [u8; 512]) {
    let hash = Sha256::digest(&bytes[..480]);
    bytes[480..].copy_from_slice(&hash);
}

pub(in crate::storage::maintenance::collection::journal) fn checksum_matches(
    bytes: &[u8; 512],
) -> bool {
    bytes[480..] == Sha256::digest(&bytes[..480])[..]
}
