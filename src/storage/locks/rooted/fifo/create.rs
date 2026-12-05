use super::{
    name::{checked_fifo_name, WRITERS_FIFO},
    open::open_fifo,
    CreatedContainmentFifo,
};
use crate::storage::locks::{
    file_identity,
    rooted::{anchor::native::native_io, RootedDirectory},
};

impl RootedDirectory {
    /// Creates the FIFO itself, so no existing-file observation can mint this
    /// event. The retained reader keeps its inode alive until its pin is made.
    pub(crate) fn create_containment_fifo(&self) -> std::io::Result<CreatedContainmentFifo> {
        use std::os::fd::AsRawFd;
        let name = checked_fifo_name(WRITERS_FIFO)?;
        // SAFETY: actual parent FD and validated NUL-terminated fixed basename.
        if unsafe { libc::mkfifoat(self.directory.as_raw_fd(), name.as_ptr().cast(), 0o600) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let file = open_fifo(&self.directory, &name)?;
        let id = file_identity(&file).map_err(native_io)?;
        self.open_pinned_fifo(WRITERS_FIFO, id, 1)?;
        Ok(CreatedContainmentFifo { file })
    }
}
