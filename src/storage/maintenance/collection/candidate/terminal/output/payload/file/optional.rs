use super::{CandidateError, File};
use crate::storage::maintenance::collection::candidate::{absent, io};

pub(super) fn file(result: std::io::Result<File>) -> Result<Option<File>, CandidateError> {
    match result {
        Ok(file) => Ok(Some(file)),
        Err(error) if absent(&error) => Ok(None),
        Err(error) => Err(io(error)),
    }
}
