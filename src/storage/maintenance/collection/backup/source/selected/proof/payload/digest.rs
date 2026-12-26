use super::{BackupIssue, File};
use sha2::{Digest, Sha256};
use std::io::Read;

/// Digest pass over the already certified selected payload, off-permit.
pub(super) fn of(file: &mut File, cancel: &dyn Fn() -> bool) -> Result<[u8; 32], BackupIssue> {
    let mut hash = Sha256::new();
    let mut buffer = [0; 4096];
    loop {
        if cancel() {
            return Err(BackupIssue::Cancelled);
        }
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(hash.finalize().into())
}
