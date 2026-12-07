use super::{CandidateError, File, RootedDirectory};
use crate::storage::maintenance::collection::candidate::{absent, io};

pub(super) fn open(parent: &RootedDirectory, name: &[u8]) -> Result<Option<File>, CandidateError> {
    match parent.open_directory_readonly(name) {
        Ok(directory) => Ok(Some(directory.pin_handle().map_err(io)?)),
        Err(error) if absent(&error) => Ok(None),
        Err(error) => Err(io(error)),
    }
}
