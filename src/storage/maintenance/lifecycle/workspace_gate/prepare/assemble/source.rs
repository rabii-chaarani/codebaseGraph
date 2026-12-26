use std::path::{Path, PathBuf};

use crate::storage::locks::{FixedControlError, RootedDirectory};

use super::super::super::prepared::placement::{Paths, Pins};

pub(super) fn paths(root: &Path, parent: PathBuf, parent_root: PathBuf, gate: PathBuf) -> Paths {
    Paths {
        root: root.to_owned(),
        parent,
        parent_root,
        gate,
    }
}

pub(super) fn pins(
    parent: &RootedDirectory,
    root: Option<&RootedDirectory>,
) -> Result<Pins, FixedControlError> {
    Ok(Pins {
        _root_pin: root.map(|directory| directory.pin_handle()).transpose()?,
        _parent_pin: parent.pin_handle()?,
    })
}
