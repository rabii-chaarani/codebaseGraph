mod controls;

use super::location::Location;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use crate::storage::maintenance::lifecycle::ownership::database_lock_path;
use std::path::PathBuf;

pub(in crate::storage::maintenance::legacy::bootstrap) struct Paths {
    pub(in crate::storage::maintenance::legacy::bootstrap) native: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) family: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) root_use: PathBuf,
    pub(in crate::storage::maintenance::legacy::bootstrap) controls: [PathBuf; 3],
}

pub(super) fn derive(location: &Location) -> Result<Paths, FixedControlError> {
    let (_, native) = database_lock_path(&location.database, false)
        .map_err(|_| invalid(Problem::InvalidRecord))?;
    let family = location
        .database
        .parent()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .join(".database-use-family.lock");
    Ok(Paths {
        native,
        family,
        root_use: location.artifact.join(".use.lock"),
        controls: controls::paths(&location.root, location.kind),
    })
}
