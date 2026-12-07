use crate::storage::maintenance::legacy::engine::{invalid, locks, FixedControlError};

use std::{fs::File, io, path::Path};

pub(super) fn present(storage: &Path) -> Result<bool, FixedControlError> {
    match File::open(storage.join("artifacts/.use.lock")) {
        Ok(file) => locks::read_coordination_incarnation(&file)
            .map_err(|_| invalid())
            .map(|header| header.is_some()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}
