pub(in crate::storage::maintenance_legacy_stream) fn put(b: &mut [u8], v: u64) {
    b[..8].copy_from_slice(&v.to_le_bytes());
}
pub(in crate::storage::maintenance_legacy_stream) fn num(b: &[u8]) -> u64 {
    u64::from_le_bytes(b[..8].try_into().unwrap())
}
