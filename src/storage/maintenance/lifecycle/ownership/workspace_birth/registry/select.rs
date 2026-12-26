use std::path::PathBuf;

use crate::error::NativeError;

use super::super::super::invalid;
use super::WorkspaceBirth;

pub(super) fn registry(birth: &WorkspaceBirth<'_>) -> Result<Option<PathBuf>, NativeError> {
    let domain = birth.domain;
    match (birth.kind, domain.scope.kind) {
        (1, 1) => domain.reference_roots[1]
            .clone()
            .map(Some)
            .ok_or_else(|| invalid("run registry missing")),
        (1, 2) => birth
            .fresh
            .path()
            .parent()
            .map(|path| Some(path.to_owned()))
            .ok_or_else(|| invalid("run registry missing")),
        (2 | 3, 1) => Ok(domain.workspace_registry(birth.kind, None)),
        (2 | 3, 2) => domain
            .workspace_registry(birth.kind, None)
            .map(Some)
            .ok_or_else(|| invalid("direct addresses missing")),
        _ => Ok(None),
    }
}
