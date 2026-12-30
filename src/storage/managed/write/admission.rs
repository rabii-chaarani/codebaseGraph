mod ownership;
mod workspace;

use super::ManagedWriteSession;
use crate::error::NativeError;
use crate::storage::containment::{collect_registry, ensure_registry_empty};
use crate::storage::managed::ManagedStore;

impl ManagedStore {
    pub(crate) fn syntax_authority(
        &self,
    ) -> Result<crate::storage::locks::WriterLease, NativeError> {
        let (writer, _domain) = self.prepare_writer()?;
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        self.recover_refresh_base(&writer, false)?;
        Ok(writer)
    }
    pub(crate) fn begin_write(&self) -> Result<ManagedWriteSession, NativeError> {
        self.admit_write(false)
    }

    pub(crate) fn begin_refresh(&self) -> Result<ManagedWriteSession, NativeError> {
        self.admit_write(true)
    }

    fn admit_write(&self, refresh: bool) -> Result<ManagedWriteSession, NativeError> {
        let (writer_lease, reference_domain) = self.prepare_writer()?;
        let phases = self.layout.phase_workspace_root();
        ensure_registry_empty(&phases).map_err(NativeError::InvalidInput)?;
        collect_registry(&phases).map_err(NativeError::InvalidInput)?;

        if refresh {
            self.recover_refresh_base(&writer_lease, false)?;
        }
        let base_generation = self.read_active_with_shared_lock()?;
        let base_id = base_generation
            .as_ref()
            .map(|value| value.generation_id.as_str());
        let (workspace, candidate) = self.stage_workspace(&reference_domain, base_id)?;
        Ok(ManagedWriteSession {
            store: self.clone(),
            workspace: Some(workspace),
            writer_lease: Some(writer_lease),
            candidate,
            base_generation,
            ready: false,
            finished: false,
            #[cfg(test)]
            publication_report: None,
        })
    }
}
