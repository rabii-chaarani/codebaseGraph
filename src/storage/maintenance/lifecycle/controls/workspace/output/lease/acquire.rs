use super::{parent, writers, RootedDirectory, WorkspaceOutputLease, WorkspaceStartupBinding};
use crate::error::NativeError;
use std::path::Path;

mod registry;

impl WorkspaceOutputLease {
    pub(in crate::storage::maintenance::lifecycle::controls) fn acquire(
        path: &Path,
    ) -> Result<Option<Self>, NativeError> {
        let Some(binding) = WorkspaceStartupBinding::discover(path.parent().unwrap_or(path))?
        else {
            return Ok(None);
        };
        let startup = binding.acquire()?;
        let directory = RootedDirectory::open(&binding.root, binding.scope.root)?;
        let Some(writers) = writers::lock(&directory, &binding.scope)? else {
            return Ok(None);
        };
        let Some(mutation) = parent::begin(&directory, &binding.scope)? else {
            return Ok(None);
        };
        let Some(origins) = registry::open(&directory, &binding.scope)? else {
            return Ok(None);
        };
        startup.recheck_building()?;
        drop(startup);
        Ok(Some(Self {
            binding,
            writers,
            origins,
            mutation,
        }))
    }
}
