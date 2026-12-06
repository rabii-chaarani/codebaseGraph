mod layout;
mod materialize;

use super::RunWorkspace;
use crate::error::NativeError;
use crate::storage::locks::open_shared_coordination;
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

impl RunWorkspace {
    pub(crate) fn create_scoped(
        runs_root: impl AsRef<Path>,
        domain: &ReferenceDomain,
        base_generation_id: Option<String>,
    ) -> Result<Self, NativeError> {
        if !domain.allows_runs_root(runs_root.as_ref())? {
            return Err(NativeError::InvalidInput(
                "reference_run_root_mismatch".into(),
            ));
        }
        Self::create_inner(runs_root.as_ref(), Some(domain), base_generation_id)
    }

    pub(super) fn create_inner(
        runs_root: &Path,
        domain: Option<&ReferenceDomain>,
        base_generation_id: Option<String>,
    ) -> Result<Self, NativeError> {
        let mutation = domain.map(ReferenceMutation::begin_in_domain).transpose()?;
        // Hold the startup lease through metadata and directory creation,
        // including when it only supplies the optional registration gate.
        let startup = domain
            .and_then(|domain| open_shared_coordination(&domain.workspace_startup_path()).ok());
        let workspace = Self::open_fresh_root(runs_root, domain, mutation, startup.is_some())?;
        workspace.initialize_contents(domain, base_generation_id)?;
        Ok(workspace)
    }
}
