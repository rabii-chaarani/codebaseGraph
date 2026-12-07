use super::super::active::ActiveSource;
use super::Site;
use crate::storage::locks::FixedControlError;
use crate::storage::locks::{path_identity, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use crate::storage::maintenance::legacy::generations_engine::managed_runs_empty;
use crate::storage::maintenance::legacy::generations_engine::member::current::read_active;
use std::path::PathBuf;

mod pick;

pub(in super::super) fn discover(
    active: &mut ActiveSource,
    storage: PathBuf,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<Site>, FixedControlError> {
    let root = RootedDirectory::open_readonly_root(
        &storage,
        path_identity(&storage).map_err(|_| invalid())?,
    )?;
    let (current, current_len, _) = read_active(&root)?;
    if active.version.is_none() && !managed_runs_empty(&root)? {
        return Ok(None);
    }
    let generations = root.open_directory_readonly(b"generations")?;
    let current = &current[..usize::from(current_len)];
    if !pick::select(root.identity(), &generations, active, current, cancel)? {
        return Ok(None);
    }
    Site::managed(storage, &active.name[..active.len]).map(Some)
}
