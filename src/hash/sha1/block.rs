pub(super) fn compress(state: &mut [u32; 5], chunk: &[u8]) {
    let mut working = *state;
    for (index, word) in schedule(chunk).into_iter().enumerate() {
        working = round(working, index, word);
    }
    for (value, addend) in state.iter_mut().zip(working) {
        *value = value.wrapping_add(addend);
    }
}

fn schedule(chunk: &[u8]) -> [u32; 80] {
    let mut words = [0u32; 80];
    for (word, bytes) in words.iter_mut().zip(chunk.chunks_exact(4)) {
        *word = u32::from_be_bytes(bytes.try_into().expect("four-byte chunk"));
    }
    for index in 16..80 {
        words[index] =
            (words[index - 3] ^ words[index - 8] ^ words[index - 14] ^ words[index - 16])
                .rotate_left(1);
    }
    words
}

fn round([a, b, c, d, e]: [u32; 5], index: usize, word: u32) -> [u32; 5] {
    let (f, k) = match index {
        0..=19 => ((b & c) | ((!b) & d), 0x5a827999),
        20..=39 => (b ^ c ^ d, 0x6ed9eba1),
        40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
        _ => (b ^ c ^ d, 0xca62c1d6),
    };
    let temp = a
        .rotate_left(5)
        .wrapping_add(f)
        .wrapping_add(e)
        .wrapping_add(k)
        .wrapping_add(word);
    [temp, a, b.rotate_left(30), c, d]
}
