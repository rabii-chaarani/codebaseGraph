pub(in crate::storage::maintenance::legacy::staging) fn put64(out: &mut [u8], value: u64) {
    out[..8].copy_from_slice(&value.to_le_bytes());
}
pub(in crate::storage::maintenance::legacy::staging) fn get64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}
