use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{try_open_locked_in_existing_parent, LockMode};

use super::ArtifactUseLease;

mod controls;
pub(super) mod directory;
mod pin;
mod write;

impl ArtifactUseLease {
    pub(crate) fn ensure_root(path: &Path) -> Result<(), NativeError> {
        let root = directory::create(path)?;
        if root.created {
            if let Some(lock) = try_open_locked_in_existing_parent(
                root.path.join(".use.lock"),
                LockMode::Exclusive,
            )? {
                Self::without_activity(root.path, root.identity, lock)
                    .write_guarded_creation_record()?;
            }
        }
        Ok(())
    }
}
