use crate::storage::locks::FileIdentity;
use sha2::{Digest, Sha256};

pub(crate) fn workspace_origin_name(
    incarnation: &[u8; 32],
    parent: FileIdentity,
    output: FileIdentity,
    operation: &[u8; 32],
) -> [u8; 64] {
    let mut hash = Sha256::new();
    hash.update(incarnation);
    append_output(&mut hash, parent, output, operation);
    let digest = hash.finalize();
    let mut name = [0; 64];
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for (index, byte) in digest.iter().enumerate() {
        name[index * 2] = HEX[(byte >> 4) as usize];
        name[index * 2 + 1] = HEX[(byte & 15) as usize];
    }
    name
}

pub(super) fn append_output(
    hash: &mut Sha256,
    parent: FileIdentity,
    output: FileIdentity,
    operation: &[u8; 32],
) {
    for id in [parent, output] {
        let (a, b) = id.fixed_words();
        hash.update(a.to_le_bytes());
        hash.update(b.to_le_bytes());
    }
    hash.update(operation);
}
