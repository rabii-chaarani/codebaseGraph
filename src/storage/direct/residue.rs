mod committed;

#[cfg(test)]
use super::filesystem::remove_if_safe_if_present;
use super::DirectStore;
#[cfg(test)]
use crate::error::NativeError;
#[cfg(test)]
use crate::storage::containment::ensure_registry_empty;
use std::fs;
#[cfg(test)]
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl DirectStore {
    /// Noncreating residue diagnostic; uncertainty keeps optional cleanup pending.
    pub(crate) fn candidate_cleanup_pending(&self) -> bool {
        self.layout.candidate_paths().iter().any(|path| {
            !matches!(fs::symlink_metadata(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        })
    }

    #[cfg(test)]
    pub(super) fn cleanup_candidate_set(&self) -> Result<(), NativeError> {
        let candidates = self.layout.candidate_paths();
        if !candidates
            .iter()
            .any(|path| fs::symlink_metadata(path).is_ok())
        {
            return Ok(());
        }
        let domain = ReferenceDomain::direct(&self.layout)?;
        let _mutation = ReferenceMutation::begin_in_domain(&domain)?;
        ensure_registry_empty(&self.layout.phase_workspace_root())
            .map_err(NativeError::InvalidInput)?;
        for path in candidates {
            remove_if_safe_if_present(&path)?;
        }
        Ok(())
    }
}
