use super::{File, FixedControlError};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use std::io::Read;

pub(super) fn postings(file: &mut File, remaining: u64) -> Result<(), FixedControlError> {
    read(file, remaining, |record| {
        u32::from_le_bytes(record[8..12].try_into().unwrap()) != 0
    })
}

pub(super) fn lengths(file: &mut File, remaining: u64) -> Result<(), FixedControlError> {
    read(file, remaining, |record| {
        record[8] <= 1 && record[9..12].iter().all(|byte| *byte == 0)
    })
}

fn read(
    file: &mut File,
    remaining: u64,
    valid: impl Fn(&[u8; 12]) -> bool,
) -> Result<(), FixedControlError> {
    if !remaining.is_multiple_of(12) {
        return Err(invalid());
    }
    let mut record = [0; 12];
    for _ in 0..remaining / 12 {
        file.read_exact(&mut record)?;
        if !valid(&record) {
            return Err(invalid());
        }
    }
    Ok(())
}
