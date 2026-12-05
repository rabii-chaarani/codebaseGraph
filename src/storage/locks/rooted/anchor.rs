mod fixed;
mod handle;
pub(super) mod native;
mod options;
mod validation;

use super::RootedDirectory;
use crate::storage::locks::{file_identity, FileIdentity};
use std::{io, path::Path};

impl RootedDirectory {
    pub(crate) fn open(path: &Path, expected: FileIdentity) -> io::Result<Self> {
        Self::open_root(path, expected, true)
    }

    pub(crate) fn open_readonly_root(path: &Path, expected: FileIdentity) -> io::Result<Self> {
        Self::open_root(path, expected, false)
    }

    fn open_root(path: &Path, expected: FileIdentity, write: bool) -> io::Result<Self> {
        let directory = options::directory_options(write).open(path)?;
        validation::require_directory(&directory)?;
        let identity = file_identity(&directory).map_err(native::native_io)?;
        if identity != expected {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Self::bound(directory, identity))
    }
}
