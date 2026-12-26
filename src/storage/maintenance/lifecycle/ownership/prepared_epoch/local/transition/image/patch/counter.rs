use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::framing::PAYLOAD_END;

mod encode;

pub(super) use encode::write;

pub(super) fn next(bytes: &[u8], position: usize) -> Result<(u64, u64, usize), Error> {
    let mut end = position;
    let mut before = 0u64;
    while end < PAYLOAD_END && bytes[end].is_ascii_digit() {
        before = before
            .checked_mul(10)
            .and_then(|n| n.checked_add(u64::from(bytes[end] - b'0')))
            .ok_or(Error::Invalid(Problem::EpochExhausted))?;
        end += 1;
    }
    if end == position || (end - position > 1 && bytes[position] == b'0') {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    let after = before
        .checked_add(1)
        .ok_or(Error::Invalid(Problem::EpochExhausted))?;
    Ok((before, after, end))
}
