use super::super::super::domain;
use super::{ReferenceMutation, RootedDirectory};
use crate::error::NativeError;
use crate::storage::maintenance_controls::{WorkspaceBinding, WORKSPACE_DOMAIN_NAME};
use crate::storage::maintenance_ownership::ArtifactRootProducerCapability;

pub(super) fn begin(
    directory: &RootedDirectory,
    scope: &WorkspaceBinding,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    let file = directory.open_readonly_file(WORKSPACE_DOMAIN_NAME)?;
    let Some(domain) = domain::read(file)? else {
        return Ok(None);
    };
    let mutation = ReferenceMutation::begin_in_domain(&domain)?;
    let Some(parent) = mutation.artifact_root_producer_capability()? else {
        return Ok(None);
    };
    if !matches(scope, &parent) {
        return Ok(None);
    }
    Ok(Some(mutation))
}

pub(super) fn matches(
    scope: &WorkspaceBinding,
    parent: &ArtifactRootProducerCapability<'_>,
) -> bool {
    parent.root_identity() == scope.parent_root
        && parent.coordination_identity() == scope.parent_coordination
        && parent.incarnation() == scope.parent_nonce
        && parent.cohort_identity() == scope.parent_cohort
}
