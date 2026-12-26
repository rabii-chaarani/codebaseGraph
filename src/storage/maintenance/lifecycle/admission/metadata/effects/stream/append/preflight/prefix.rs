use super::{invalid, AdmissionError, MutationGrant, Problem};
use crate::storage::locks::read_fixed_range;
use std::fs::File;

pub(super) fn verify(
    stream: &File,
    offset: u64,
    read: &mut [u8],
    expected: &[u8],
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    grant.check_time()?;
    read_fixed_range(stream, offset, read)?;
    if read != expected {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
