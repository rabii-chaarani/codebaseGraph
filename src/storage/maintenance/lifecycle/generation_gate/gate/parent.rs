use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::origin::observe_artifact_root_scope;

use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn current_parent_scope(
    root: &RootedDirectory,
    memory: &CleanupMemory,
) -> Result<RootOriginBinding, NativeError> {
    let artifacts = root.open_directory_readonly(b"artifacts")?;
    let scope = observe_artifact_root_scope(&artifacts, memory)?
        .ok_or_else(|| NativeError::InvalidInput("generation_gate_parent_unverified".into()))?;
    Ok(RootOriginBinding {
        root: scope.root,
        coordination: scope.coordination,
        cohort: scope.cohort,
        publication_binding: scope.publication_binding,
        incarnation: scope.incarnation,
    })
}
