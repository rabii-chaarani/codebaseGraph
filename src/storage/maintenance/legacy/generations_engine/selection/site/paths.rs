use super::Site;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::invalid;
use std::path::{Path, PathBuf};

pub(in super::super) fn generation(
    storage: &Path,
    name: &[u8],
) -> Result<PathBuf, FixedControlError> {
    let member = std::str::from_utf8(name).map_err(|_| invalid())?;
    Ok(storage.join("generations").join(member))
}

impl Site {
    pub(super) fn managed(storage: PathBuf, name: &[u8]) -> Result<Self, FixedControlError> {
        let member = generation(&storage, name)?;
        let artifact = storage.join("artifacts");
        Ok(Self {
            storage,
            member,
            artifact,
        })
    }
}
