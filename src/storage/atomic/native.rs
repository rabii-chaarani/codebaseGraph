use std::{fs, io, path::Path};

// The standard library selects the native replacement operation.
pub(super) fn replace(temporary: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(not(windows))]
pub(super) fn sync_directory(path: &Path) -> io::Result<()> {
    fs::File::open(path)?.sync_all()
}

#[cfg(windows)]
pub(super) fn sync_directory(_: &Path) -> io::Result<()> {
    // std cannot flush a Windows directory. The staged file was synced before rename.
    Ok(())
}
