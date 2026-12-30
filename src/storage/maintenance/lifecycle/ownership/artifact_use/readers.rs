use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{try_open_locked_in_existing_parent, LockMode};

use super::super::{absolute, directory_identity};
use super::ArtifactUseLease;

#[cfg(test)]
mod existing;

impl ArtifactUseLease {
    /// Observe an existing shared use guard without starting producer activity.
    #[cfg(test)]
    pub(crate) fn try_existing_shared_read(path: &Path) -> Result<Option<Self>, NativeError> {
        let root = absolute(path)?;
        let Some(identity) = existing::directory(&root)? else {
            return Ok(None);
        };
        let Some(lock) = existing::shared(&root)? else {
            return Ok(None);
        };
        let lease = Self::without_activity(root, identity, lock);
        lease.revalidate()?;
        Ok(Some(lease))
    }

    pub(crate) fn try_exclusive(path: &Path) -> Result<Option<Self>, NativeError> {
        let root = absolute(path)?;
        let identity = directory_identity(&root)?;
        let Some(lock) =
            try_open_locked_in_existing_parent(root.join(".use.lock"), LockMode::Exclusive)?
        else {
            return Ok(None);
        };
        let lease = Self::without_activity(root, identity, lock);
        lease.revalidate()?;
        Ok(Some(lease))
    }
}
