use super::super::super::super::FixedFileStamp;
use super::super::digest;
use super::{CandidateError, RootedDirectory};

pub(super) fn capture(
    directory: &RootedDirectory,
) -> Result<Option<([u8; 32], FixedFileStamp)>, CandidateError> {
    match digest::receipt_digest(directory) {
        Ok(facts) => Ok(Some(facts)),
        Err(CandidateError::Io(std::io::ErrorKind::NotFound) | CandidateError::InvalidEvidence) => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

pub(super) fn reopen(
    directory: &RootedDirectory,
    stamp: FixedFileStamp,
) -> Result<std::fs::File, CandidateError> {
    use super::super::super::super::{admission, io};
    use crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME;
    let file = directory.open_readonly_file(ORIGIN_NAME).map_err(io)?;
    stamp.recheck(&file).map_err(admission)?;
    Ok(file)
}
