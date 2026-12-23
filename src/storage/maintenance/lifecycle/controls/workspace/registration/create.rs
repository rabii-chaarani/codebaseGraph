use super::{ReferenceDomain, WorkspaceRegistration};
use crate::error::NativeError;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::LockedFile;
use crate::storage::run_workspace::ParentRunScope;
use {
    crate::storage::maintenance::lifecycle::ownership::initialize_workspace_publisher,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};

mod controls;
pub(in crate::storage::maintenance::lifecycle::controls) mod parent;

impl WorkspaceRegistration {
    pub(crate) fn create(
        fresh: &FreshReferenceRoot,
        domain: &ReferenceDomain,
        mutation: &ReferenceMutation<'_>,
        owner: &LockedFile,
        kind: u8,
    ) -> Result<Option<Self>, NativeError> {
        Self::create_with_parent(fresh, domain, mutation, owner, kind, None)
    }

    pub(crate) fn create_with_parent(
        fresh: &FreshReferenceRoot,
        domain: &ReferenceDomain,
        mutation: &ReferenceMutation<'_>,
        owner: &LockedFile,
        kind: u8,
        parent: Option<&ParentRunScope>,
    ) -> Result<Option<Self>, NativeError> {
        if !parent::admitted(kind, parent, domain)? {
            return Ok(None);
        }
        let Some(created) = initialize_workspace_publisher(fresh, domain, mutation, owner, kind)?
        else {
            return Ok(None);
        };
        let startup = controls::finish(&created, fresh.path(), domain, kind, parent)?;
        Ok(Some(Self::new(startup, domain)))
    }
}
