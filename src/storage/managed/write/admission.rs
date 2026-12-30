mod ownership;
#[cfg(test)]
mod workspace;

#[cfg(test)]
use super::ManagedWriteSession;
use crate::error::NativeError;
#[cfg(test)]
use crate::storage::containment::collect_registry;
use crate::storage::containment::ensure_registry_empty;
use crate::storage::managed::ManagedStore;

impl ManagedStore {
    pub(crate) fn syntax_authority(
        &self,
    ) -> Result<crate::storage::locks::WriterLease, NativeError> {
        let (writer, _domain) = self.prepare_writer()?;
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        self.recover_refresh_base(&writer, false)?;
        // Fresh syntax destinations also use the canonical maintenance
        // admission. Never recreate a missing lease for an old generation.
        if std::fs::read_dir(self.layout.generations_root())
            .is_ok_and(|mut entries| entries.next().is_none())
            && matches!(self.layout.active_pointer_path().symlink_metadata(),Err(e) if e.kind()==std::io::ErrorKind::NotFound)
        {
            use crate::storage::locks::{try_open_locked, LockMode};
            for path in [
                self.layout.state_lock_path(),
                self.layout.worker_lock_path(),
            ] {
                let _ = try_open_locked(path, LockMode::Exclusive);
            }
        }
        Ok(writer)
    }
}
#[cfg(test)]
impl ManagedStore {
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
