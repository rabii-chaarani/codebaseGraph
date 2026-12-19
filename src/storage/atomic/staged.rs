mod path;

#[cfg(test)]
pub(super) use path::temp_path_for_writer;

use crate::error::NativeError;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;

pub(super) fn publish(
    destination: &Path,
    payload: &[u8],
    before_rename: impl FnOnce() -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    let temporary = path::temp_path_for(destination);
    let file = create_new_file(&temporary)?;
    let result = write_and_rename(file, payload, &temporary, destination, before_rename);
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn write_and_rename(
    mut file: File,
    payload: &[u8],
    temporary: &Path,
    destination: &Path,
    before_rename: impl FnOnce() -> Result<(), NativeError>,
) -> Result<(), NativeError> {
    file.write_all(payload)?;
    file.sync_all()?;
    // Close the handle before rename or cleanup, including on Windows.
    drop(file);
    before_rename()?;
    super::native::replace(temporary, destination)?;
    Ok(())
}

pub(crate) fn create_new_file(path: &Path) -> Result<File, NativeError> {
    Ok(OpenOptions::new().write(true).create_new(true).open(path)?)
}
