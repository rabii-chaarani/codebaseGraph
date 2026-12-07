use super::{File, FixedControlError, FixedControlProblem};
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::budget::ReservedBytes;

/// Read at most the caller-reserved capacity, including an EOF check, and
/// reject in-place metadata changes. Address recheck uses a fresh fixed open;
/// retaining an old FD alone is not evidence about its current public name.
pub(crate) fn read_fixed_control(
    file: &mut File,
    stamp: &FixedFileStamp,
    buffer: &mut ReservedBytes,
) -> Result<usize, FixedControlError> {
    use std::io::{Read, Seek, SeekFrom};
    stamp.recheck(file)?;
    let len = usize::try_from(stamp.len())
        .map_err(|_| FixedControlError::Invalid(FixedControlProblem::Oversized))?;
    if len > buffer.as_slice().len() {
        return Err(FixedControlError::Invalid(FixedControlProblem::Oversized));
    }
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut buffer.as_mut_slice()[..len])?;
    let mut extra = [0; 1];
    if file.read(&mut extra)? != 0 {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    stamp.recheck(file)?;
    Ok(len)
}
