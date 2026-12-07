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
    /// Low-level entry operation only. Caller retains actual namespace ownership
    /// and the exact source's creation/origin proof; this helper grants neither.
    pub(crate) fn rename_file_no_replace(
        &self,
        name: &[u8],
        destination: &Self,
        target: &[u8],
        expected: FileIdentity,
    ) -> std::io::Result<()> {
        self.rename_no_replace(name, destination, target, expected, false)
    }
    pub(crate) fn rename_directory_no_replace(
        &self,
        name: &[u8],
        destination: &Self,
        target: &[u8],
        expected: FileIdentity,
    ) -> std::io::Result<()> {
        self.rename_no_replace(name, destination, target, expected, true)
    }
    fn rename_no_replace(
        &self,
        name: &[u8],
        destination: &Self,
        target: &[u8],
        expected: FileIdentity,
        directory: bool,
    ) -> std::io::Result<()> {
        let source_name = checked_relative_name(name)?;
        let target_name = checked_relative_name(target)?;
        let source = self.relative_handle(name, false, directory, true, false)?;
        super::check_identity(&source, expected, io::ErrorKind::InvalidInput)?;
        #[cfg(unix)]
        unix::rename(self, &source_name, destination, &target_name)?;
        #[cfg(windows)]
        {
            let _ = source_name;
            windows::rename(&source, destination, &target_name[..target.len()])?;
        }
        #[cfg(not(any(unix, windows)))]
        return Err(io::ErrorKind::Unsupported.into());
        let moved = destination.relative_handle(target, false, directory, false, false)?;
        super::check_identity(&moved, expected, io::ErrorKind::InvalidData)
    }
}
