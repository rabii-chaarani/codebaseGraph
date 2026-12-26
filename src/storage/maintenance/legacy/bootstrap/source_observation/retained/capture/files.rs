mod names;
mod state;

use super::Pins;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use std::path::PathBuf;

pub(super) fn open<'a>(
    root: &RootedDirectory,
    paths: &'a [PathBuf; 3],
) -> Result<Option<(Pins, &'a [u8])>, FixedControlError> {
    let Some(state) = state::open(root, names::filename(&paths[1])?)? else {
        return Ok(None);
    };
    let gate = root.open_readonly_file(names::filename(&paths[0])?)?;
    let owner_name = names::filename(&paths[2])?;
    let owner = root.open_metadata_file(owner_name)?;
    Ok(Some((Pins { state, gate, owner }, owner_name)))
}
