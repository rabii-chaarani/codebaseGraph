use super::File;
use crate::storage::maintenance::collection::candidate::{io, CandidateError};
use sha2::{Digest, Sha256};
use std::io::Read;

pub(super) fn read(
    file: &mut File,
    directory: bool,
    cancel: &dyn Fn() -> bool,
) -> Result<(u64, [u8; 32]), CandidateError> {
    let mut hash = Sha256::new();
    let mut length = 0u64;
    let mut buffer = [0; 8192];
    if !directory {
        loop {
            if cancel() {
                return Err(CandidateError::Cancelled);
            }
            let count = file.read(&mut buffer).map_err(io)?;
            if count == 0 {
                break;
            }
            length = length
                .checked_add(count as u64)
                .ok_or(CandidateError::InvalidEvidence)?;
            hash.update(&buffer[..count]);
        }
    }
    Ok((length, hash.finalize().into()))
}
