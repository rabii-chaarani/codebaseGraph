mod directory;
mod handles;

use super::RootedDirectory;
use std::fs::File;

impl RootedDirectory {
    pub(crate) fn create_new(&self, name: &[u8]) -> std::io::Result<File> {
        self.child(name, true)
    }
    pub(crate) fn open_existing(&self, name: &[u8]) -> std::io::Result<File> {
        self.child(name, false)
    }
    fn child(&self, name: &[u8], create: bool) -> std::io::Result<File> {
        self.relative_handle(name, create, false, false, true)
    }
    pub(crate) fn open_readonly_file(&self, name: &[u8]) -> std::io::Result<File> {
        self.relative_handle(name, false, false, false, false)
    }
    /// Query the named inode without requesting data access. Windows permits
    /// this while its exclusive creator still denies read/write/delete sharing.
    pub(crate) fn open_metadata_file(&self, name: &[u8]) -> std::io::Result<File> {
        self.relative_handle_access(name, false, false, false, false, true)
    }
}
