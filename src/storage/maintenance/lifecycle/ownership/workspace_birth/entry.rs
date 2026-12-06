use crate::error::NativeError;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::LockedFile;

use super::super::{ReferenceDomain, ReferenceMutation};
use super::FreshWorkspacePublisher;

pub(super) struct WorkspaceBirth<'a> {
    pub(super) fresh: &'a FreshReferenceRoot,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) owner: &'a LockedFile,
    pub(super) kind: u8,
}

/// Register a newly created workspace under a live producer capability.
pub(in crate::storage) fn initialize_workspace_publisher(
    fresh: &FreshReferenceRoot,
    domain: &ReferenceDomain,
    mutation: &ReferenceMutation<'_>,
    owner: &LockedFile,
    kind: u8,
) -> Result<Option<FreshWorkspacePublisher>, NativeError> {
    super::initialize(
        WorkspaceBirth {
            fresh,
            domain,
            owner,
            kind,
        },
        mutation,
    )
}
