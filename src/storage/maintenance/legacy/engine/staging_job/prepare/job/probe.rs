mod owner;

pub(super) use owner::source;

use super::super::super::super::{invalid, locks, staging, RootedDirectory};
use super::FixedControlError;
use std::path::Path;

pub(super) fn open(path: &Path) -> Result<Option<RootedDirectory>, FixedControlError> {
    let identity = match locks::path_identity(path) {
        Ok(id) => id,
        Err(_) if !path.exists() => return Ok(None),
        Err(_) => return Err(invalid()),
    };
    RootedDirectory::open_readonly_root(path, identity)
        .map(Some)
        .map_err(Into::into)
}

pub(super) fn known_payload(root: &RootedDirectory) -> Result<bool, FixedControlError> {
    let mut known = false;
    let mut scratch = [0; 4096];
    root.visit_entries(&mut scratch, &mut |name| {
        known |= staging::staging_profile(name).is_some();
        Ok(())
    })?;
    Ok(known)
}
