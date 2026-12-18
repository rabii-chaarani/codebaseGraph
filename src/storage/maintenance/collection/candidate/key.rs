pub(in crate::storage::maintenance::collection::candidate) fn lower_hex(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
}
pub(in crate::storage::maintenance::collection::candidate) fn decode_key(
    name: &[u8; 64],
) -> [u8; 32] {
    let mut key = [0; 32];
    let digit = |b: u8| if b <= b'9' { b - b'0' } else { b - b'a' + 10 };
    for (i, pair) in name.as_chunks::<2>().0.iter().enumerate() {
        key[i] = digit(pair[0]) * 16 + digit(pair[1]);
    }
    key
}
pub(in crate::storage::maintenance::collection::candidate) fn encode_key(
    key: &[u8; 32],
) -> [u8; 64] {
    let mut name = [0; 64];
    let digits = b"0123456789abcdef";
    for (i, b) in key.iter().enumerate() {
        name[i * 2] = digits[(b >> 4) as usize];
        name[i * 2 + 1] = digits[(b & 15) as usize];
    }
    name
}
