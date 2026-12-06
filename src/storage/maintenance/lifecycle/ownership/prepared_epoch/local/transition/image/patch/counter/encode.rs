use sha2::{Digest, Sha256};

use super::super::framing::{PAYLOAD_END, SUFFIX};

pub(in crate::storage::maintenance::lifecycle::ownership::prepared_epoch::local::transition::image::patch) fn write(
    bytes: &mut [u8],
    position: usize,
    after: u64,
) {
    let mut decimal = [0; 20];
    let mut cursor = decimal.len();
    let mut number = after;
    loop {
        cursor -= 1;
        decimal[cursor] = b'0' + (number % 10) as u8;
        number /= 10;
        if number == 0 {
            break;
        }
    }
    let digits = &decimal[cursor..];
    let end = position + digits.len();
    let payload_end = end + SUFFIX.len();
    bytes[position..end].copy_from_slice(digits);
    bytes[end..payload_end].copy_from_slice(SUFFIX);
    bytes[payload_end..PAYLOAD_END].fill(0);
    bytes[8..12].copy_from_slice(&((payload_end - 12) as u32).to_le_bytes());
    let checksum = Sha256::digest(&bytes[..PAYLOAD_END]);
    bytes[PAYLOAD_END..].copy_from_slice(&checksum);
}
