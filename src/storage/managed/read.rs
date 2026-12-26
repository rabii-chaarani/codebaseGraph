mod confirm;
mod lease;
mod pointer;
mod snapshot;

use super::ManagedStore;
use crate::error::NativeError;
use std::path::PathBuf;
use std::sync::Arc;

use self::lease::GenerationLease;

#[derive(Debug)]
pub(crate) struct ManagedReadSnapshot {
    pub generation_id: String,
    pub db_path: PathBuf,
    pub manifest_path: PathBuf,
    pub published_at_ms: u64,
    _lease: Arc<GenerationLease>,
    _publication: Option<crate::storage::locks::StateLease>,
    pub logical_size_bytes: u64,
    pub physical_size_bytes: u64,
}

impl ManagedStore {
    pub(crate) fn open_read(&self) -> Result<ManagedReadSnapshot, NativeError> {
        self.resolve_active_read()?.ok_or_else(|| {
            NativeError::InvalidInput(
                "managed storage does not have an active generation".to_string(),
            )
        })
    }

    pub(crate) fn resolve_active_read(&self) -> Result<Option<ManagedReadSnapshot>, NativeError> {
        self.read_snapshot(false)
    }
    pub(crate) fn read_snapshot(
        &self,
        coordinated: bool,
    ) -> Result<Option<ManagedReadSnapshot>, NativeError> {
        // An absence probe must preserve exclusive creation for the first producer.
        if pointer::existing_metadata(&self.layout.active_pointer_path())?.is_none() {
            return Ok(None);
        }
        let state_lease = self.open_state_lock(crate::storage::locks::LockMode::Shared)?;
        let mut snapshot = self
            .read_active_generation()?
            .map(|active| self.open_snapshot(active.generation_id))
            .transpose()?;
        if let Some(s) = snapshot.as_mut().filter(|_| coordinated) {
            s._publication = Some(state_lease);
        }
        Ok(snapshot)
    }
}
