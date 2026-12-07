use crate::storage::layout::managed::current::read_current;
use crate::storage::locks::{path_identity, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::files::generation::open_generation;
use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;
use std::path::Path;

pub(super) struct Directories {
    pub(super) root: RootedDirectory,
    pub(super) directory: RootedDirectory,
    pub(super) current: FixedFileStamp,
}

pub(super) fn open(path: &Path, generation: &[u8]) -> Result<Option<Directories>, EvidenceError> {
    let root = RootedDirectory::open_readonly_root(path, path_identity(path)?)
        .map_err(|e| EvidenceError::Io(e.kind()))?;
    let current = read_current(&root)?;
    let mut id = [0; 128];
    id[..generation.len()].copy_from_slice(generation);
    let len = generation.len() as u8;
    if current.0 == id && current.1 == len {
        return Ok(None);
    }
    let directory = open_generation(&root, &id, len)?;
    Ok(Some(Directories {
        root,
        directory,
        current: current.2,
    }))
}
