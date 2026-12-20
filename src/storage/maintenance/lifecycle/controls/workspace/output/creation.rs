pub(super) mod binding;
pub(super) mod path;

use super::lease::WorkspaceOutputLease;
use crate::{error::NativeError, storage::locks::RootedDirectory};
use std::path::Path;

pub(super) struct Destination<'a> {
    pub(super) scope: WorkspaceOutputLease,
    pub(super) parent: RootedDirectory,
    pub(super) name: &'a [u8],
}

pub(super) fn acquire(path: &Path) -> Result<Option<Destination<'_>>, NativeError> {
    let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
        return Ok(None);
    };
    Ok(
        path::resolve(path, &scope.binding)?.map(|(parent, name)| Destination {
            scope,
            parent,
            name,
        }),
    )
}
