use super::RunReferenceScope;
use crate::error::NativeError;
use crate::storage::locks::path_identity;
use std::path::Path;

pub(super) fn matches_run(root: &Path, scope: &RunReferenceScope) -> Result<bool, NativeError> {
    if scope.version != 1 || scope.run != path_identity(root)? || !scope.domain.revalidate()? {
        return Ok(false);
    }
    let parent = root
        .parent()
        .ok_or_else(|| NativeError::InvalidInput("run parent missing".into()))?;
    scope.domain.allows_runs_root(parent)
}
