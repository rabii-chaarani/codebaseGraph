use std::fs::File;

use crate::storage::locks::{file_identity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::PublisherBinding;

use super::super::super::super::errors::{fixed_invalid, fixed_native};

mod file;
mod name;

use file::Opened;

pub(super) fn exact<'a>(
    binding: &PublisherBinding,
    root: &RootedDirectory,
    selector: &'a File,
    index: usize,
) -> Result<Opened<'a>, FixedControlError> {
    let (name, id) = name::checked(binding, index)?;
    let file = if index == 0 {
        if file_identity(&root.open_metadata_file(name)?).map_err(fixed_native)? != id {
            return Err(fixed_invalid());
        }
        Opened::Selector(selector)
    } else {
        Opened::Data(root.open_existing(name)?)
    };
    if file_identity(file.file()).map_err(fixed_native)? != id {
        return Err(fixed_invalid());
    }

    Ok(file)
}
