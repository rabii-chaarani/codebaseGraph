use super::WorkspaceBinding;
use crate::storage::maintenance::lifecycle::ownership::ArtifactRootProducerCapability;

pub(in super::super) fn matches(
    scope: &WorkspaceBinding,
    parent: &ArtifactRootProducerCapability<'_>,
) -> bool {
    parent.root_identity() == scope.parent_root
        && parent.coordination_identity() == scope.parent_coordination
        && parent.incarnation() == scope.parent_nonce
        && parent.cohort_identity() == scope.parent_cohort
}
