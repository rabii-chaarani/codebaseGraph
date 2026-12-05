use crate::storage::locks::FileIdentity;

pub(crate) fn id_put(b: &mut [u8], id: FileIdentity) {
    let (a, c) = id.fixed_words();
    b[..8].copy_from_slice(&a.to_le_bytes());
    b[8..16].copy_from_slice(&c.to_le_bytes());
}
