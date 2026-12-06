use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::archive::GenerationReceipts;
use crate::storage::maintenance::lifecycle::generations::leaf::failure::SelectionError;
use crate::storage::maintenance::lifecycle::generations::scope::current_origin_scope;
use std::path::Path;

mod directory;
mod receipts;
mod recheck;

pub(super) struct Site {
    root: RootedDirectory,
    pub(super) directory: RootedDirectory,
    pub(super) current: FixedFileStamp,
    pub(super) closed: GenerationReceipts,
}

pub(super) fn observe(
    storage: &Path,
    artifacts: &Path,
    generation: &[u8],
    memory: &CleanupMemory,
) -> Result<Site, SelectionError> {
    let scope = current_origin_scope(artifacts, memory)?.ok_or(SelectionError::Unknown)?;
    let directory::Directories {
        root,
        directory,
        current,
    } = directory::open(storage, generation)?.ok_or(SelectionError::Active)?;
    let closed = receipts::read(&directory, root.identity(), generation, scope)?;
    Ok(Site {
        root,
        directory,
        current,
        closed,
    })
}
