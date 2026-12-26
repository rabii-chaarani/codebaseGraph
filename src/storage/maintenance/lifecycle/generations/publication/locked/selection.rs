use std::path::Path;

use crate::error::NativeError;
use crate::storage::layout::managed::current::read_current;
use crate::storage::locks::{path_identity, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::generation_gate::error::invalid;
use crate::storage::maintenance::lifecycle::generation_gate::files::generation::open_generation;
use crate::storage::maintenance::lifecycle::generation_gate::names::component::fixed_id;

pub(super) struct Selection {
    pub(super) root: RootedDirectory,
    pub(super) directory: RootedDirectory,
    pub(super) id: [u8; 128],
    pub(super) len: u8,
    pub(super) current: FixedFileStamp,
}

pub(super) fn observe(path: &Path, generation: &str) -> Result<Selection, NativeError> {
    let root = RootedDirectory::open(path, path_identity(path)?)?;
    let (id, len) = fixed_id(generation)?;
    let directory = open_generation(&root, &id, len)?;
    let current = read_current(&root)?;
    if current.0 != id || current.1 != len {
        return Err(invalid("generation_current_changed"));
    }
    Ok(Selection {
        root,
        directory,
        id,
        len,
        current: current.2,
    })
}
