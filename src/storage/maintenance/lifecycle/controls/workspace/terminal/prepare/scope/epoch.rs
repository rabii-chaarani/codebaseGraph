use super::super::super::{invalid, trace};
use super::super::{CleanupMemory, FixedControlError, ReferenceDomain};
use crate::storage::maintenance::lifecycle::controls::WorkspaceBinding;
use {
    crate::storage::maintenance::lifecycle::admission::prepare_scoped_invalidation,
    crate::storage::maintenance::lifecycle::admission::PreparedScopedInvalidation,
};

pub(in super::super) fn prepare(
    domain: &ReferenceDomain,
    memory: &CleanupMemory,
    scope: &WorkspaceBinding,
) -> Result<PreparedScopedInvalidation, FixedControlError> {
    let epoch =
        prepare_scoped_invalidation(domain, memory).inspect_err(|error| trace("epoch", error))?;
    let recorded = (
        scope.parent_root,
        scope.parent_coordination,
        scope.parent_nonce,
        scope.parent_cohort,
    );
    if recorded != epoch.root_facts() {
        return Err(invalid("parent_artifact_scope"));
    }
    Ok(epoch)
}
