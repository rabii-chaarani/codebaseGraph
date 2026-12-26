mod gate;
mod read;

use crate::storage::locks::{
    FixedControlError, FixedControlScratch, FixedLockedFile, RootedDirectory,
};
use std::fs::File;
use std::path::{Path, PathBuf};

pub(super) struct Controls<'a> {
    pub(super) state: File,
    pub(super) gate: FixedLockedFile,
    pub(super) root: RootedDirectory,
    _root_file: File,
    pub(super) owner_name: &'a [u8],
}

pub(super) fn open<'a>(
    root_path: &Path,
    paths: &'a [PathBuf; 3],
    scratch: &mut FixedControlScratch,
) -> Result<Option<Controls<'a>>, FixedControlError> {
    let Some((root, root_file)) = read::directory(root_path, scratch)? else {
        return Ok(None);
    };
    let Some(gate) = gate::shared(&paths[0], scratch)? else {
        return Ok(None);
    };
    let Some(state) = read::file(&paths[1], scratch)? else {
        return Ok(None);
    };
    let owner_name = read::owner_name(&paths[2])?;
    Ok(Some(Controls {
        state,
        gate,
        root,
        _root_file: root_file,
        owner_name,
    }))
}
