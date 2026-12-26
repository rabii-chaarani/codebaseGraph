use super::super::super::creation::{acquire, binding};
use super::{RootedDirectory, WorkspaceCreatedDirectory, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::storage::locks::set_created_file_nonce;
use std::path::Path;

impl WorkspaceCreatedDirectory {
    pub(crate) fn create_new(path: &Path) -> Result<Option<Self>, NativeError> {
        let Some(destination) = acquire(path)? else {
            return Ok(None);
        };
        let directory = destination.parent.create_directory(destination.name)?;
        Self::record(
            destination.scope,
            destination.parent,
            directory,
            destination.name,
        )
    }

    pub(super) fn record(
        scope: WorkspaceOutputLease,
        parent: RootedDirectory,
        directory: RootedDirectory,
        name: &[u8],
    ) -> Result<Option<Self>, NativeError> {
        let mut operation = [0; 32];
        if getrandom::fill(&mut operation).is_err()
            || set_created_file_nonce(&directory.pin_handle()?, &operation).is_err()
        {
            return Ok(None);
        }
        let binding = binding::created(
            &scope.binding,
            parent.identity(),
            directory.identity(),
            operation,
            name,
        );
        parent.sync_namespace()?;
        Ok(Some(Self {
            directory,
            parent,
            binding,
            scope,
        }))
    }
}
