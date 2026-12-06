mod prefix;

pub(super) use self::prefix::read_matching_prefix;

use crate::storage::locks::{
    read_fixed_range, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedFileStamp,
};
use std::fs::File;

pub(super) fn bounded_image(file: &File, buffer: &mut [u8]) -> Result<usize, Error> {
    let stamp = FixedFileStamp::capture(file, Kind::File)?;
    let len = usize::try_from(stamp.len()).map_err(|_| Error::Invalid(Problem::Changed))?;
    if len > buffer.len() {
        return Err(Problem::Changed.into());
    }
    read_fixed_range(file, 0, &mut buffer[..len])?;
    stamp.recheck(file)?;
    Ok(len)
}
