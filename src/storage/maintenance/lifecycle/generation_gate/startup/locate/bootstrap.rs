use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generation_gate::gate::parent::current_parent_scope;
use crate::storage::maintenance::lifecycle::generation_gate::startup::receipts;

pub(super) fn require_open(
    root: &RootedDirectory,
    parent_path: &Path,
    memory: &CleanupMemory,
) -> Result<(), NativeError> {
    let directory = RootedDirectory::open_readonly_root(parent_path, path_identity(parent_path)?)?;
    receipts::require_open(&directory, root.identity(), |scope| {
        current_parent_scope(root, memory).is_ok_and(|observed| observed == scope)
    })
}
