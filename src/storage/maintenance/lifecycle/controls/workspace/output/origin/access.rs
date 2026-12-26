use super::{FileIdentity, WorkspaceOriginFile};
use crate::storage::locks::file_identity;
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

impl WorkspaceOriginFile<'_> {
    pub(crate) fn identity(&self) -> FileIdentity {
        self.identity
    }

    pub(crate) fn len(&self) -> std::io::Result<u64> {
        Ok(self.file.metadata()?.len())
    }

    pub(crate) fn sync_all(&self) -> std::io::Result<()> {
        self.file.sync_all()
    }

    pub(crate) fn sync_parent(&self) -> std::io::Result<()> {
        let named = file_identity(&self.scope.origins.open_readonly_file(&self.name)?)
            .map_err(|_| invalid_control_io())?;
        if named != self.identity {
            return Err(invalid_control_io());
        }
        self.scope.origins.sync_namespace()
    }
}
