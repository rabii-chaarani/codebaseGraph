use crate::storage::maintenance::legacy::engine::{
    FixedControlError, FixedControlKind, FixedFileStamp, RootedDirectory,
};

use std::io;

mod wire;

pub(super) fn read(root: &RootedDirectory) -> Result<Option<String>, FixedControlError> {
    let mut pointer = match root.open_readonly_file(b"active.json") {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let stamp = FixedFileStamp::capture(&pointer, FixedControlKind::File)?;
    let id = wire::generation(&mut pointer, stamp.len())?;
    stamp.recheck(&pointer)?;
    stamp.recheck(&root.open_readonly_file(b"active.json")?)?;
    Ok(Some(id))
}
