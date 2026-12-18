use super::super::SourceAddress;
use sha2::{Digest, Sha256};

pub(super) fn matches(address: &SourceAddress<'_>, key: [u8; 64], database_name: &[u8]) -> bool {
    key == configured_key(address)
        && address
            .database
            .file_name()
            .map(|name| name.as_encoded_bytes())
            == Some(database_name)
}

fn configured_key(address: &SourceAddress<'_>) -> [u8; 64] {
    let mut hash = Sha256::new();
    hash.update(address.database.as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(address.manifest.as_os_str().as_encoded_bytes());
    let mut key = [0; 64];
    for (digits, byte) in key.as_chunks_mut::<2>().0.iter_mut().zip(hash.finalize()) {
        digits[0] = b"0123456789abcdef"[(byte >> 4) as usize];
        digits[1] = b"0123456789abcdef"[(byte & 15) as usize];
    }
    key
}
