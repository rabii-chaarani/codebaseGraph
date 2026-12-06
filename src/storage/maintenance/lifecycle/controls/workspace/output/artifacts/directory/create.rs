use super::{RootedDirectory, WorkspaceCreatedDirectory, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::storage::locks::set_created_file_nonce;
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::controls::workspace::output::creation::binding,
    crate::storage::maintenance::lifecycle::controls::workspace::output::creation::path,
};

impl WorkspaceCreatedDirectory {
    pub(crate) fn create_new(path: &Path) -> Result<Option<Self>, NativeError> {
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let Some((parent, name)) = path::resolve(path, &scope.binding)? else {
            return Ok(None);
        };
        let directory = parent.create_directory(name)?;
        Self::record(scope, parent, directory, name)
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
