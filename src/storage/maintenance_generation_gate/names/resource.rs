use crate::storage::maintenance_generation_gate::wire::fingerprint::digest;

pub(crate) fn resource_name() -> [u8; 83] {
    *b".database-use-97ad9f2c7f86b10f58a6f136bf8579cf8d878c8c33a2dd9acbc5217e639a11c6.lock"
}
pub(crate) fn resource_name_for(basename: &[u8]) -> [u8; 83] {
    let hash = digest(basename);
    let mut name = [0; 83];
    name[..14].copy_from_slice(b".database-use-");
    for (i, b) in hash.iter().enumerate() {
        name[14 + i * 2] = b"0123456789abcdef"[(b >> 4) as usize];
        name[15 + i * 2] = b"0123456789abcdef"[(b & 15) as usize];
    }
    name[78..].copy_from_slice(b".lock");
    name
}
