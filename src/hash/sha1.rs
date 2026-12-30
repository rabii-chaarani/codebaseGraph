mod block;
pub(crate) use block::compress as compress_block;

#[cfg(test)]
const INITIAL: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];

#[cfg(test)]
pub(super) fn digest(input: &[u8]) -> [u8; 20] {
    let mut state = INITIAL;
    let message = padded_message(input);
    for chunk in message.as_chunks::<64>().0.iter() {
        block::compress(&mut state, chunk);
    }
    let mut output = [0; 20];
    for (dest, word) in output.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        dest.copy_from_slice(&word.to_be_bytes());
    }
    output
}

#[cfg(test)]
fn padded_message(input: &[u8]) -> Vec<u8> {
    let bit_len = (input.len() as u64) * 8;
    let mut message = input.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    message
}
