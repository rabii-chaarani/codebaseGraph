use super::RootedDirectory;
use crate::storage::locks::{file_identity, rooted::anchor::native::native_io};

impl RootedDirectory {
    pub(crate) fn open_directory_readonly(&self, name: &[u8]) -> std::io::Result<Self> {
        let directory = self.relative_handle(name, false, true, false, false)?;
        let identity = file_identity(&directory).map_err(native_io)?;
        Ok(Self::bound(directory, identity))
    }
    pub(crate) fn create_directory(&self, name: &[u8]) -> std::io::Result<Self> {
        self.child_directory(name, true)
    }
    pub(crate) fn open_directory(&self, name: &[u8]) -> std::io::Result<Self> {
        self.child_directory(name, false)
    }
    fn child_directory(&self, name: &[u8], create: bool) -> std::io::Result<Self> {
        let directory = self.relative_handle(name, create, true, false, true)?;
        let identity = file_identity(&directory).map_err(native_io)?;
        Ok(Self::bound(directory, identity))
    }
}
