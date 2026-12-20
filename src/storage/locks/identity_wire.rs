//! The first 16 bytes of a fixed identity field hold volume then index.
//! Callers validate frame lengths before selecting the field.
use super::FileIdentity;

pub(crate) fn encode(bytes: &mut [u8], id: FileIdentity) {
    let (a, b) = id.fixed_words();
    bytes[..8].copy_from_slice(&a.to_le_bytes());
    bytes[8..16].copy_from_slice(&b.to_le_bytes());
}

pub(crate) fn decode(bytes: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(
        u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
    )
}

#[cfg(test)]
#[test]
fn preserves_little_endian_words_and_adjacent_fields() {
    let id = FileIdentity::from_fixed_words(0x0807060504030201, 0x100f0e0d0c0b0a09);
    let mut bytes = [0xff; 18];
    encode(&mut bytes[1..], id);
    assert_eq!(
        bytes,
        [255, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 255]
    );
    assert_eq!(decode(&bytes[1..]), id);
}
