#[cfg(not(windows))]
use std::fs::{self, File};
use std::{io, path::Path};
#[cfg(not(windows))]
pub(super) fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(super) use windows::replace_file;
#[cfg(not(windows))]
pub(super) fn sync_directory(path: &Path) -> io::Result<()> {
    let directory = File::open(path)?;
    directory.sync_all()
}

#[cfg(windows)]
pub(super) fn sync_directory(_path: &Path) -> io::Result<()> {
    // MOVEFILE_WRITE_THROUGH above provides the publication durability guarantee.
    Ok(())
}
