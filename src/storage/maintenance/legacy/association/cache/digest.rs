use super::super::{fixed, ByteSource, FileSource, FixedFileStamp, LegacyIssue};
use sha2::{Digest, Sha256};
use std::fs::File;

pub(in crate::storage::maintenance::legacy::association) fn file_digest(
    file: &File,
    stamp: FixedFileStamp,
    cancel: &dyn Fn() -> bool,
) -> Result<[u8; 32], LegacyIssue> {
    let source = FileSource {
        file,
        len: stamp.len(),
    };
    let mut buffer = [0; 4096];
    let mut at = 0;
    let mut hash = Sha256::new();
    while at < source.len() {
        if cancel() {
            return Err(LegacyIssue::Cancelled);
        }
        let n = ((source.len() - at) as usize).min(buffer.len());
        let got = source.read_at(at, &mut buffer[..n])?;
        if got == 0 {
            return Err(LegacyIssue::Changed);
        }
        hash.update(&buffer[..got]);
        at += got as u64;
    }
    stamp.recheck(file).map_err(fixed)?;
    Ok(hash.finalize().into())
}
