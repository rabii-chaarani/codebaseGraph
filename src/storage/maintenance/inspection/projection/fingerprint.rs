use super::{reader::SpanReader, ProjectionFailure};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use std::{fs::File, io::Read};

pub(in crate::storage::maintenance::inspection::projection) fn fingerprint(
    file: &File,
    memory: &CleanupMemory,
) -> Result<[u8; 32], ProjectionFailure> {
    use sha2::{Digest, Sha256};
    let _floor = memory.reserve(8192 + std::mem::size_of::<Sha256>())?;
    let mut input = SpanReader::new(file, 0, file.metadata()?.len())?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 8192];
    loop {
        let read = input.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hash.update(&buffer[..read]);
    }
    Ok(hash.finalize().into())
}

pub(super) fn require_fingerprint(
    file: &File,
    memory: &CleanupMemory,
    expected: &[u8; 32],
) -> Result<(), ProjectionFailure> {
    if &fingerprint(file, memory)? != expected {
        return Err(ProjectionFailure::Changed);
    }
    Ok(())
}
