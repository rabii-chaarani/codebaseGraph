use super::{locks, MaintenanceCursor};

pub(super) const SIZE: usize = 72 + crate::storage::maintenance::CURSOR_BYTES;

pub(super) fn encode(
    managed: locks::FileIdentity,
    removed: locks::FileIdentity,
    cohort_digest: [u8; 32],
    cursor: &MaintenanceCursor,
) -> [u8; SIZE] {
    let mut bytes = [0; SIZE];
    bytes[..8].copy_from_slice(b"CGGENDON");
    for (offset, id) in [(8, managed), (24, removed)] {
        let (a, b) = id.fixed_words();
        bytes[offset..offset + 8].copy_from_slice(&a.to_le_bytes());
        bytes[offset + 8..offset + 16].copy_from_slice(&b.to_le_bytes());
    }
    bytes[40..72].copy_from_slice(&cohort_digest);
    bytes[72..].copy_from_slice(&cursor.encode());
    bytes
}
