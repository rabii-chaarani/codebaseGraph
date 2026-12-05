use sha2::{Digest, Sha256};

use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::super::super::super::super::super::{REFERENCE_EPOCH_MAGIC, REFERENCE_EPOCH_SIZE};

pub(super) const SUFFIX: &[u8] = br#","covered":true}"#;
pub(super) const PAYLOAD_END: usize = REFERENCE_EPOCH_SIZE - 32;

pub(super) fn verify(bytes: &[u8]) -> Result<(), Error> {
    if bytes[..8] != REFERENCE_EPOCH_MAGIC[..]
        || Sha256::digest(&bytes[..PAYLOAD_END]).as_slice() != &bytes[PAYLOAD_END..]
    {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    Ok(())
}

pub(super) fn counter_position(bytes: &[u8], template: &[u8]) -> Result<usize, Error> {
    let marker = br#""counter":"#;
    let position = template
        .windows(marker.len())
        .position(|w| w == marker)
        .ok_or(Error::Invalid(Problem::InvalidRecord))?
        + marker.len();
    if bytes[12..position] != template[12..position] {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(position)
}

pub(super) fn verify_suffix(bytes: &[u8], end: usize) -> Result<(), Error> {
    let length = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    if end + SUFFIX.len() != 12 + length
        || bytes.get(end..end + SUFFIX.len()) != Some(SUFFIX)
        || bytes[12 + length..PAYLOAD_END].iter().any(|b| *b != 0)
    {
        return Err(Error::Invalid(Problem::InvalidRecord));
    }
    Ok(())
}
