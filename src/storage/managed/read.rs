use super::generation::{
    read_generation_metadata, validate_ready_generation, ActiveGeneration, MANAGED_SCHEMA_VERSION,
};
use super::ManagedStore;
use crate::error::NativeError;
use crate::storage::layout::generation::validate_generation_id;
use crate::storage::locks::{open_shared_coordination, LockMode, LockedFile};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_generation_gate::{
    observe_generation_disposition, GenerationDisposition,
};
use crate::storage::maintenance_ownership::DatabaseUseLease;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug)]
struct GenerationLease {
    lock: Option<LockedFile>,
    _database_use: [DatabaseUseLease; 2],
}
impl GenerationLease {
    fn new(lock: Option<LockedFile>, database_use: [DatabaseUseLease; 2]) -> Self {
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

#[derive(Debug)]
pub(crate) struct ManagedReadSnapshot {
    pub generation_id: String,
    pub db_path: PathBuf,
    pub manifest_path: PathBuf,
    pub published_at_ms: u64,
    _lease: Arc<GenerationLease>,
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
        // A read probe before first publication must not create the storage
        // root/state lock: doing so would erase the later genuine producer's
        // exclusive root-creation event and leave its outputs untracked.
        match fs::symlink_metadata(self.layout.active_pointer_path()) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        let _state_lease = self.open_state_lock(LockMode::Shared)?;
        let Some(active) = self.read_active_generation()? else {
            return Ok(None);
        };
        let generation = self.layout.generation(&active.generation_id)?;
        let root = fs::symlink_metadata(generation.root())?;
        if !root.is_dir() || root.file_type().is_symlink() {
            return Err(NativeError::InvalidInput(
                "managed generation root is not an owned directory".into(),
            ));
        }
        let lock = open_shared_coordination(&generation.lease_path()).ok();
        // Missing/unwritable optional generation coordination must not deny an
        // otherwise committed read. Actual physical DB/manifest family guards
        // protect this snapshot even in that legacy/unknown metadata case.
        let database_use = [
            DatabaseUseLease::acquire_shared(&generation.db_path())?,
            DatabaseUseLease::acquire_shared(&generation.manifest_path())?,
        ];
        // Fixed, noncreating optional metadata observation while the actual
        // generation lease is held. Only a verified FINAL blocks late reads;
        // untracked/unknown optional records cannot deny a committed read.
        if let Ok(memory) = CleanupMemory::new(64 * 1024) {
            if matches!(
                observe_generation_disposition(&self.layout, &generation, &memory),
                Ok(GenerationDisposition::Final)
            ) {
                return Err(NativeError::InvalidInput(
                    "managed graph generation was retired; rebuild required".into(),
                ));
            }
        }
        validate_ready_generation(&generation)?;
        let metadata = read_generation_metadata(&generation)?;
        let lease = Arc::new(GenerationLease::new(lock, database_use));
        Ok(Some(ManagedReadSnapshot {
            generation_id: active.generation_id,
            db_path: generation.db_path(),
            manifest_path: generation.manifest_path(),
            published_at_ms: metadata.published_at_ms,
            _lease: lease,
            logical_size_bytes: metadata.logical_size_bytes,
            physical_size_bytes: metadata.physical_size_bytes,
        }))
    }

    pub(crate) fn read_active_generation(&self) -> Result<Option<ActiveGeneration>, NativeError> {
        let path = self.layout.active_pointer_path();
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => {
                return Err(NativeError::InvalidInput(format!(
                    "active generation pointer is not a regular file: {}",
                    path.display()
                )))
            }
            Ok(_) => {}
        }
        let text = fs::read_to_string(path)?;
        let active: ActiveGeneration = serde_json::from_str(&text)?;
        if active.schema_version != MANAGED_SCHEMA_VERSION {
            return Err(NativeError::InvalidInput(format!(
                "active generation pointer has schema_version {}, expected {}",
                active.schema_version, MANAGED_SCHEMA_VERSION
            )));
        }
        validate_generation_id(&active.generation_id)?;
        Ok(Some(active))
    }

    pub(super) fn read_active_with_shared_lock(
        &self,
    ) -> Result<Option<ActiveGeneration>, NativeError> {
        let _lease = self.open_state_lock(LockMode::Shared)?;
        self.read_active_generation()
    }
}
