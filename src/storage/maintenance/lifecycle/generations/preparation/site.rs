use crate::storage::layout::managed::current::read_current;
use crate::storage::locks::{FileIdentity, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;
use std::path::Path;

pub(in crate::storage::maintenance::lifecycle::generations) fn retired_root(
    path: &Path,
    managed: FileIdentity,
    generation: (&[u8; 128], u8),
) -> Result<(RootedDirectory, FixedFileStamp), EvidenceError> {
    let root = RootedDirectory::open_readonly_root(path, managed)
        .map_err(|e| EvidenceError::Io(e.kind()))?;
    let current = read_current(&root)?;
    if &current.0 == generation.0 && current.1 == generation.1 {
        return Err(EvidenceError::Changed);
    }
    Ok((root, current.2))
}

pub(in crate::storage::maintenance::lifecycle::generations) mod names;

pub(in crate::storage::maintenance::lifecycle::generations) fn require_generation(
    root: &RootedDirectory,
    generation: (&[u8; 128], u8),
    expected: FileIdentity,
) -> Result<RootedDirectory, EvidenceError> {
    match names::observe(root, generation, expected)? {
        names::DirectoryObservation::Present(directory) => Ok(directory),
        names::DirectoryObservation::Missing => {
            Err(EvidenceError::Io(std::io::ErrorKind::NotFound))
        }
        names::DirectoryObservation::Replaced => Err(EvidenceError::Changed),
    }
}
