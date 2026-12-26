use super::SLOTS;

pub(super) fn index(bytes: &[u8]) -> usize {
    let mut hash = 14695981039346656037u64;
    for byte in bytes {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(1099511628211);
    }
    hash as usize % SLOTS
}
