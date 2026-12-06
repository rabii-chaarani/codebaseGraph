use super::{invalid, File, FixedControlError};
use std::io::Read;

pub(super) fn advance(
    file: &mut File,
    remaining: &mut u64,
    next_postings: u64,
) -> Result<u64, FixedControlError> {
    if *remaining < 12 {
        return Err(invalid());
    }
    let mut tail = [0; 12];
    file.read_exact(&mut tail)?;
    *remaining -= 12;
    let offset = u64::from_le_bytes(tail[..8].try_into().unwrap());
    let frequency = u32::from_le_bytes(tail[8..].try_into().unwrap());
    if offset != next_postings || frequency == 0 {
        return Err(invalid());
    }
    next_postings
        .checked_add(u64::from(frequency) * 12)
        .ok_or_else(invalid)
}
