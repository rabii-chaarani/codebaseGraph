use std::fmt::Write as _;
pub(in crate::artifact_store) fn decode_key(text: &str) -> [u8; 32] {
    let mut key = [0; 32];
    for (i, pair) in text.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let digit = |b: u8| if b <= b'9' { b - b'0' } else { b - b'a' + 10 };
        key[i] = (digit(pair[0]) << 4) | digit(pair[1]);
    }
    key
}
pub(in crate::artifact_store) fn hex_lower(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut output, "{byte:02x}").expect("writing to a String cannot fail");
    }
    output
}
