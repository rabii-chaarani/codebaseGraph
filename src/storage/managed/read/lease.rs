use crate::error::NativeError;
use crate::storage::layout::generation::GenerationPaths;
use crate::storage::locks::{open_shared_coordination, LockedFile};
use crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease;
use std::fs;

#[derive(Debug)]
pub(super) struct GenerationLease {
    lock: Option<LockedFile>,
    _database_use: [DatabaseUseLease; 2],
}

impl GenerationLease {
    pub(super) fn acquire(
        generation: &GenerationPaths,
    ) -> Result<(Option<LockedFile>, [DatabaseUseLease; 2]), NativeError> {
        let root = fs::symlink_metadata(generation.root())?;
        if !root.is_dir() || root.file_type().is_symlink() {
            return Err(NativeError::InvalidInput(
                "managed generation root is not an owned directory".into(),
            ));
        }
        // Physical DB/manifest leases also protect a legacy generation whose
        // optional coordination record cannot be opened.
        let lock = open_shared_coordination(&generation.lease_path()).ok();
        let database_use = [
            DatabaseUseLease::acquire_shared(&generation.db_path())?,
            DatabaseUseLease::acquire_shared(&generation.manifest_path())?,
        ];
        Ok((lock, database_use))
    }

    pub(super) fn new(lock: Option<LockedFile>, database_use: [DatabaseUseLease; 2]) -> Self {
        Self {
            lock,
            _database_use: database_use,
        }
    }
}

impl Drop for GenerationLease {
    fn drop(&mut self) {
        // Reader release is only lease release. The joined controller observes
        // the completion opportunity; no unbounded janitor runs in a destructor.
        drop(self.lock.take());
    }
}
