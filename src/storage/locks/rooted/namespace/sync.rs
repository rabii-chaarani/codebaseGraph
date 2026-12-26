#[cfg(windows)]
mod windows;

use super::RootedDirectory;
use std::io;

impl RootedDirectory {
    pub(crate) fn sync_namespace(&self) -> io::Result<()> {
        #[cfg(not(windows))]
        {
            self.directory.sync_all()
        }
        #[cfg(windows)]
        {
            windows::flush_namespace(self)
        }
    }
}
