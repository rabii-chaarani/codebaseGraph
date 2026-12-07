use super::{ByteSource, Source, StagingIssue};
use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance::legacy::staging) fn payload(
    source: &Source<'_>,
    cancel: &dyn Fn() -> bool,
) -> Result<[u8; 32], StagingIssue> {
    let mut sha = Sha256::new();
    let mut offset = 0u64;
    let mut bytes = [0; 4096];
    while offset < source.len {
        if cancel() {
            return Err(StagingIssue::Cancelled);
        }
        let count = source.read_at(offset, &mut bytes)?;
        if count == 0 {
            return Err(StagingIssue::Changed);
        }
        sha.update(&bytes[..count]);
        offset = offset
            .checked_add(count as u64)
            .ok_or(StagingIssue::Unknown)?;
    }
    Ok(sha.finalize().into())
}
