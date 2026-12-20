pub(super) mod binding;
pub(super) mod path;

use crate::{error::NativeError, storage::locks::RootedDirectory};
use std::path::Path;

pub(super) struct Destination<'a> {
    pub(super) scope: super::lease::WorkspaceOutputLease,
    pub(super) parent: RootedDirectory,
    pub(super) name: &'a [u8],
}

pub(super) fn acquire(path: &Path) -> Result<Option<Destination<'_>>, NativeError> {
    let Some(scope) = super::lease::WorkspaceOutputLease::acquire(path)? else {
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
