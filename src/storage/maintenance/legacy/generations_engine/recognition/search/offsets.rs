use super::{File, FixedControlError};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use std::io::Read;

pub(super) fn validate(file: &mut File, remaining: u64) -> Result<(), FixedControlError> {
    if !remaining.is_multiple_of(8) {
        return Err(invalid());
    }
    let mut prior = None;
    let mut record = [0; 8];
    for _ in 0..remaining / 8 {
        file.read_exact(&mut record)?;
        let offset = u64::from_le_bytes(record);
        if prior.map_or(offset != 8, |old| offset <= old) {
            return Err(invalid());
        }
        prior = Some(offset);
    }
    Ok(())
}
