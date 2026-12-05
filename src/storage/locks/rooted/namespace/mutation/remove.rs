#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use crate::storage::locks::{
    rooted::{name::checked_relative_name, RootedDirectory},
    FileIdentity,
};
use std::io;

impl RootedDirectory {
    pub(crate) fn unlink_file(&self, name: &[u8], expected: FileIdentity) -> std::io::Result<()> {
        self.remove_entry(name, expected, false)
    }
    /// Atomic empty-only removal. Unknown siblings always produce NotEmpty;
    /// no recursive walk, control recreation or forced-delete fallback exists.
    pub(crate) fn remove_empty_directory(
        &self,
        name: &[u8],
        expected: FileIdentity,
    ) -> std::io::Result<()> {
        self.remove_entry(name, expected, true)
    }
    fn remove_entry(
        &self,
        name: &[u8],
        expected: FileIdentity,
        directory: bool,
    ) -> std::io::Result<()> {
        let native = checked_relative_name(name)?;
        let file = self.relative_handle(name, false, directory, true, false)?;
        super::check_identity(&file, expected, io::ErrorKind::InvalidInput)?;
        #[cfg(unix)]
        unix::unlink(self, &native, directory)?;
        #[cfg(windows)]
        {
            let _ = native;
            windows::unlink(&file)?;
        }
        #[cfg(not(any(unix, windows)))]
        return Err(io::ErrorKind::Unsupported.into());
        drop(file);
        Ok(())
    }
}
