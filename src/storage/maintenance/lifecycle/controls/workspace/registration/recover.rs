use super::{ReferenceDomain, WorkspaceRegistration, WorkspaceStartupBinding};
use crate::error::NativeError;
use crate::storage::locks::{file_identity, LockedFile};
use crate::storage::maintenance::lifecycle::ownership::ReferenceMutation;
use std::path::Path;

mod admit;
mod scope;
mod worker;

impl WorkspaceRegistration {
    /// Reacquire a run registration with its live owner and reference mutation.
    pub(in crate::storage) fn recover_run(
        root: &Path,
        domain: &ReferenceDomain,
        owner: &LockedFile,
        mutation: &ReferenceMutation<'_>,
    ) -> Result<Option<Self>, NativeError> {
        let Some(observed) = scope::read(root)? else {
            return Ok(None);
        };
        let startup = WorkspaceStartupBinding::new(
            root,
            domain,
            observed.scope,
            file_identity(&observed.file)?,
        );
        let registration = Self::new(startup, domain);
        admit::verify(&registration, domain, owner, mutation, 1)?;
        Ok(Some(registration))
    }
}
