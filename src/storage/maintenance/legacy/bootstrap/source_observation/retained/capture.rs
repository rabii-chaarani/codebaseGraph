mod files;

use super::Pins;
use crate::storage::locks::{
    path_identity, FixedControlError, FixedControlProblem as Problem, RootedDirectory,
};
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::{Path, PathBuf};

pub(super) struct Capture<'a> {
    pub(super) root: RootedDirectory,
    pub(super) pins: Pins,
    pub(super) owner_name: &'a [u8],
}

pub(super) fn open<'a>(
    path: &Path,
    paths: &'a [PathBuf; 3],
) -> Result<Option<Capture<'a>>, FixedControlError> {
    let identity = path_identity(path).map_err(|_| invalid(Problem::Changed))?;
    let root = RootedDirectory::open_readonly_root(path, identity)?;
    let Some((pins, owner_name)) = files::open(&root, paths)? else {
        return Ok(None);
    };
    Ok(Some(Capture {
        root,
        pins,
        owner_name,
    }))
}
