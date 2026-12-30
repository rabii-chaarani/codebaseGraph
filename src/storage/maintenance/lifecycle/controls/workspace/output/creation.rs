pub(super) mod binding;
#[cfg(test)]
pub(super) mod path;

#[cfg(test)]
use crate::{error::NativeError, storage::locks::RootedDirectory};
#[cfg(test)]
use std::path::Path;

#[cfg(test)]
pub(super) struct Destination<'a> {
    pub(super) scope: super::lease::WorkspaceOutputLease,
    pub(super) parent: RootedDirectory,
    pub(super) name: &'a [u8],
}

#[cfg(test)]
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
