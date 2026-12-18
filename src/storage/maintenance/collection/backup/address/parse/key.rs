pub(super) fn decode(encoded: &[u8; 64]) -> Option<[u8; 32]> {
    let mut key = [0; 32];
    for (out, pair) in key.iter_mut().zip(encoded.as_chunks::<2>().0.iter()) {
        *out = nibble(pair[0])? * 16 + nibble(pair[1])?;
    }
    Some(key)
}

fn nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}
