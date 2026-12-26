use super::missing_ok;
use crate::error::NativeError;
use std::{fs, path::Path};

pub(in crate::storage::run_workspace::cleanup::directory) fn visit_children(
    path: &Path,
    visit: fn(&Path) -> Result<(), NativeError>,
) -> Result<bool, NativeError> {
    let Some(entries) = missing_ok(fs::read_dir(path))? else {
        return Ok(false);
    };
    for entry in entries {
        if let Some(entry) = missing_ok(entry)? {
            visit(&entry.path())?;
        }
    }
    Ok(true)
}
