use super::{File, FixedControlError};
use crate::storage::maintenance::legacy::generations_engine::invalid;

mod postings;
mod term;

/// Track the previous term's byte length and the start of the next posting list.
pub(super) struct Cursor {
    previous_len: usize,
    next_postings: u64,
}

pub(super) fn start() -> Cursor {
    Cursor {
        previous_len: 0,
        next_postings: 8,
    }
}

pub(super) fn validate(
    cursor: &mut Cursor,
    file: &mut File,
    remaining: &mut u64,
    previous: &mut [u8],
    bytes: &[u8],
) -> Result<(), FixedControlError> {
    term::validate(&previous[..cursor.previous_len], bytes)?;
    previous[..bytes.len()].copy_from_slice(bytes);
    cursor.previous_len = bytes.len();
    cursor.next_postings = postings::advance(file, remaining, cursor.next_postings)?;
    Ok(())
}
