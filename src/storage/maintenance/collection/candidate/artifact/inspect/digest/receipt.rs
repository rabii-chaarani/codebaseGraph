use super::super::super::super::{
    admission, io, CandidateError, FixedControlKind, FixedFileStamp, RootedDirectory,
};
use sha2::{Digest, Sha256};
use std::io::Read;

pub(in crate::storage::maintenance::collection::candidate::artifact) fn receipt_digest(
    directory: &RootedDirectory,
) -> Result<([u8; 32], FixedFileStamp), CandidateError> {
    let mut file = directory
        .open_readonly_file(crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME)
        .map_err(io)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(admission)?;
    if stamp.len() > 2048 {
        return Err(CandidateError::InvalidEvidence);
    }
    let mut hash = Sha256::new();
    let mut buffer = [0; 512];
    loop {
        let n = file.read(&mut buffer).map_err(io)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    stamp.recheck(&file).map_err(admission)?;
    Ok((hash.finalize().into(), stamp))
}
