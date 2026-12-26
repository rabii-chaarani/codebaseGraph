use super::super::super::super::{
    admission, io, locks, CandidateError, FixedControlKind, FixedFileStamp,
};
use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance::collection::candidate::artifact::inspect) fn hash_payload(
    file: &std::fs::File,
    cancel: &dyn Fn() -> bool,
) -> Result<(u64, [u8; 32]), CandidateError> {
    let stamp = FixedFileStamp::capture(file, FixedControlKind::File).map_err(admission)?;
    let mut hash = Sha256::new();
    let mut offset = 0u64;
    let mut buffer = [0; 4096];
    while offset < stamp.len() {
        if cancel() {
            return Err(CandidateError::Cancelled);
        }
        let count = ((stamp.len() - offset).min(buffer.len() as u64)) as usize;
        locks::read_fixed_range(file, offset, &mut buffer[..count]).map_err(io)?;
        hash.update(&buffer[..count]);
        offset += count as u64;
    }
    stamp.recheck(file).map_err(admission)?;
    Ok((offset, hash.finalize().into()))
}
