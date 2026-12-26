use super::super::super::KeyBytes;
use crate::hash::compress_block as compress;
use crate::storage::maintenance::inspection::validation::ValidationIssue;

pub(in super::super) fn hash(mut input: impl KeyBytes) -> Result<[u8; 20], ValidationIssue> {
    let mut state = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let mut block = [0; 64];
    let mut used = 0usize;
    let mut length = 0u64;
    while let Some(byte) = input.next_key_byte()? {
        block[used] = byte;
        used += 1;
        length = length.checked_add(1).ok_or(ValidationIssue::Overflow)?;
        if used == block.len() {
            compress(&mut state, &block);
            used = 0;
        }
    }
    let bits = length.checked_mul(8).ok_or(ValidationIssue::Overflow)?;
    finish(&mut state, &mut block, used, bits);
    let mut digest = [0; 20];
    for (chunk, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    Ok(digest)
}

fn finish(state: &mut [u32; 5], block: &mut [u8; 64], mut used: usize, bits: u64) {
    block[used] = 0x80;
    used += 1;
    if used > 56 {
        block[used..].fill(0);
        compress(state, block);
        block.fill(0);
    } else {
        block[used..56].fill(0);
    }
    block[56..].copy_from_slice(&bits.to_be_bytes());
    compress(state, block);
}
