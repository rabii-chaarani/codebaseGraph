mod gate;

pub(super) use gate::shared_gate;

use super::super::super::addresses::{GATE, STATE};
use crate::error::NativeError;
use std::fs::File;
use std::io::ErrorKind;
use std::path::Path;
use {crate::storage::locks::path_identity, crate::storage::locks::RootedDirectory};

pub(super) struct OpenSource {
    pub(super) root: RootedDirectory,
    pub(super) state: File,
    pub(super) gate: File,
}

pub(super) fn open(parent: &Path) -> Result<Option<OpenSource>, NativeError> {
    let root = RootedDirectory::open_readonly_root(parent, path_identity(parent)?)?;
    let state = match root.open_readonly_file(STATE) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let gate = root.open_readonly_file(GATE)?;
    Ok(Some(OpenSource { root, state, gate }))
}
