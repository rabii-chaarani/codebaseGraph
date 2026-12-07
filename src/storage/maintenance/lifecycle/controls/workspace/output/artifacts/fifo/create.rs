use super::{WorkspaceCreatedFifo, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
use std::path::Path;

mod evidence;
mod namespace;

impl WorkspaceCreatedFifo {
    pub(crate) fn create_new(path: &Path) -> Result<Option<Self>, NativeError> {
        if path.file_name().and_then(|name| name.to_str()) != Some("writers.fifo") {
            return Ok(None);
        }
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let parent = namespace::resolve(path, &scope.binding)?;
        let mut operation = [0; 32];
        getrandom::fill(&mut operation).map_err(|_| invalid_control_io())?;
        let created = parent.create_containment_fifo()?;
        evidence::bind(scope, parent, created, operation).map(Some)
    }
}
