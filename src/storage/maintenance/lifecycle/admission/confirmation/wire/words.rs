use super::FileIdentity;

pub(super) fn put_id(bytes: &mut [u8], id: FileIdentity) {
    let (a, b) = id.fixed_words();
    bytes[..8].copy_from_slice(&a.to_le_bytes());
    bytes[8..16].copy_from_slice(&b.to_le_bytes());
}

pub(super) fn get_id(bytes: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(
        u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
    )
}
