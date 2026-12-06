use std::io::{Error, ErrorKind};

use crate::storage::locks::{directory_not_empty_error, file_identity, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::retirement::removal::names::inspect::ControlledNames;

pub(super) fn verify(
    directory: &RootedDirectory,
    names: &ControlledNames<'_>,
    entry: &[u8],
    grant: &mut MutationGrant,
) -> Result<usize, Error> {
    grant
        .check_time()
        .map_err(|_| Error::from(ErrorKind::TimedOut))?;
    let index = names
        .iter()
        .position(|(name, _)| *name == entry)
        .ok_or_else(directory_not_empty_error)?;
    let id = names[index].1.ok_or(ErrorKind::InvalidData)?;
    if file_identity(&directory.open_readonly_file(entry)?)
        .map_err(|_| Error::from(ErrorKind::InvalidData))?
        != id
    {
        return Err(ErrorKind::InvalidData.into());
    }
    Ok(index)
}
