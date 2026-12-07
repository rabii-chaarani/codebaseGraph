pub(super) fn encode(b: u8, encoded: &mut [u8; 6]) -> &[u8] {
    match b {
        b'"' => b"\\\"",
        b'\\' => b"\\\\",
        8 => b"\\b",
        12 => b"\\f",
        10 => b"\\n",
        13 => b"\\r",
        9 => b"\\t",
        0..=31 => {
            encoded[..4].copy_from_slice(b"\\u00");
            encoded[4] = b"0123456789abcdef"[(b >> 4) as usize];
            encoded[5] = b"0123456789abcdef"[(b & 15) as usize];
            encoded
        }
        _ => {
            encoded[0] = b;
            &encoded[..1]
        }
    }
}
