mod disposition;

use super::{GenerationLease, ManagedReadSnapshot};
use crate::error::NativeError;
use crate::storage::managed::{
    generation::{bundle::validate_ready_generation, metadata::read_generation_metadata},
    ManagedStore,
};
use std::sync::Arc;

impl ManagedStore {
    pub(super) fn open_snapshot(
        &self,
        generation_id: String,
    ) -> Result<ManagedReadSnapshot, NativeError> {
        let generation = self.layout.generation(&generation_id)?;
        let (lock, database_use) = GenerationLease::acquire(&generation)?;
        self.check_read_disposition(&generation)?;
        validate_ready_generation(&generation)?;
        let metadata = read_generation_metadata(&generation)?;
        Ok(ManagedReadSnapshot {
            generation_id,
            db_path: generation.db_path(),
            manifest_path: generation.manifest_path(),
            published_at_ms: metadata.published_at_ms,
            _lease: Arc::new(GenerationLease::new(lock, database_use)),
            _publication: None,
            logical_size_bytes: metadata.logical_size_bytes,
            physical_size_bytes: metadata.physical_size_bytes,
        })
    }
}
