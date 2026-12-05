mod metadata;

pub(super) use self::metadata::existing_metadata;

use crate::error::NativeError;
use crate::storage::layout::generation::validate_generation_id;
use crate::storage::managed::{
    generation::{ActiveGeneration, MANAGED_SCHEMA_VERSION},
    ManagedStore,
};
use std::fs;

impl ManagedStore {
    pub(crate) fn read_active_generation(&self) -> Result<Option<ActiveGeneration>, NativeError> {
        let path = self.layout.active_pointer_path();
        if !metadata::regular_pointer_exists(&path)? {
            return Ok(None);
        }
        let active: ActiveGeneration = serde_json::from_str(&fs::read_to_string(path)?)?;
        if active.schema_version != MANAGED_SCHEMA_VERSION {
            return Err(NativeError::InvalidInput(format!(
                "active generation pointer has schema_version {}, expected {}",
                active.schema_version, MANAGED_SCHEMA_VERSION
            )));
        }
        validate_generation_id(&active.generation_id)?;
        Ok(Some(active))
    }
}
