use super::{BackupIssue, PathBuf};
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::layout::managed::paths::generation_root;
use crate::storage::locks::{path_identity, RootedDirectory};
use std::path::Path;

mod pointer;

pub(super) fn paths(storage: &Path) -> Result<(PathBuf, PathBuf), BackupIssue> {
    let root = RootedDirectory::open_readonly_root(
        storage,
        path_identity(storage).map_err(|_| BackupIssue::Changed)?,
    )?;
    let active = pointer::read(&root)?;
    if active.schema_version != 2 {
        return Err(BackupIssue::Unknown);
    }
    let generation_root =
        generation_root(storage, &active.generation_id).map_err(|_| BackupIssue::Unknown)?;
    let generation = GenerationPaths::new(generation_root, active.generation_id);
    Ok((generation.db_path(), generation.manifest_path()))
}
