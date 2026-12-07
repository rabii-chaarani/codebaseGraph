use crate::storage::layout::managed::current::read_current;
use crate::storage::locks::{path_identity, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generations::discovery::scan::failure::WalkError;
use std::path::Path;

pub(super) fn root(path: &Path) -> Result<RootedDirectory, WalkError> {
    RootedDirectory::open_readonly_root(path, path_identity(path).map_err(WalkError::Observation)?)
        .map_err(WalkError::from)
}

pub(super) struct Scan {
    pub(super) generation: [u8; 128],
    pub(super) generation_len: u8,
    pub(super) current: FixedFileStamp,
    pub(super) generations: RootedDirectory,
}

pub(super) fn scan(root: &RootedDirectory) -> Result<Scan, WalkError> {
    let current = read_current(root).map_err(WalkError::Observation)?;
    let generations = root.open_directory_readonly(b"generations")?;
    Ok(Scan {
        generation: current.0,
        generation_len: current.1,
        current: current.2,
        generations,
    })
}
