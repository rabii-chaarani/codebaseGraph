mod checkpoint;
mod committed;

use super::{filesystem::remove_if_safe_if_present, DirectStore};
use crate::error::NativeError;
use crate::storage::containment::ensure_registry_empty;
use std::fs;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl DirectStore {
    pub(super) fn candidate_mutation(&self) -> Result<ReferenceMutation<'static>, NativeError> {
        let domain = ReferenceDomain::direct(&self.layout)?;
        ReferenceMutation::begin_in_domain(&domain)
    }
    pub(super) fn cleanup_candidate_set(&self) -> Result<(), NativeError> {
        self.require_unjournaled()?;
        self.require_clear_checkpoint()?;
        let candidates = self.layout.candidate_paths();
        if !candidates
            .iter()
            .any(|path| fs::symlink_metadata(path).is_ok())
        {
            return Ok(());
        }
        let _mutation = self.candidate_mutation()?;
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        for path in candidates {
            remove_if_safe_if_present(&path)?;
        }
        Ok(())
    }
}
