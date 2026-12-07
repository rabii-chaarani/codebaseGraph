use crate::storage::locks::FileIdentity;

pub(in crate::storage::maintenance::legacy::association) fn put_u64(bytes: &mut [u8], value: u64) {
    bytes[..8].copy_from_slice(&value.to_le_bytes());
}
pub(in crate::storage::maintenance::legacy::association) fn get_u64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}
pub(in crate::storage::maintenance::legacy::association) fn put_id(
    bytes: &mut [u8],
    identity: FileIdentity,
) {
    let (a, b) = identity.fixed_words();
    put_u64(bytes, a);
    put_u64(&mut bytes[8..], b);
}
pub(in crate::storage::maintenance::legacy::association) fn get_id(bytes: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(get_u64(bytes), get_u64(&bytes[8..]))
}
