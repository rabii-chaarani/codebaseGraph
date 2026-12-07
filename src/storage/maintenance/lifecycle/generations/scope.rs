use crate::storage::locks::{path_identity, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::origin::observe_artifact_root_scope;
use std::path::Path;

use crate::error::NativeError;

pub(super) fn current_origin_scope(
    path: &Path,
    memory: &CleanupMemory,
) -> Result<Option<RootOriginBinding>, NativeError> {
    let root = RootedDirectory::open_readonly_root(path, path_identity(path)?)?;
    let observed = observe_artifact_root_scope(&root, memory)?;
    Ok(observed.map(|scope| RootOriginBinding {
        root: scope.root,
        coordination: scope.coordination,
        cohort: scope.cohort,
        publication_binding: scope.publication_binding,
        incarnation: scope.incarnation,
    }))
}
