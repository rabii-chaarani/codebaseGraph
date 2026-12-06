pub(super) fn words(block: &[u8; 64]) -> [u32; 80] {
    let mut words = [0u32; 80];
    for (i, word) in words[..16].iter_mut().enumerate() {
        *word = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
    }
    for i in 16..80 {
        words[i] = (words[i - 3] ^ words[i - 8] ^ words[i - 14] ^ words[i - 16]).rotate_left(1);
    }
    words
}
