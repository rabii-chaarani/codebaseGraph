use super::name::checked_fifo_name;
use crate::storage::locks::{rooted::RootedDirectory, FileIdentity};

impl RootedDirectory {
    /// Caller must retain actual terminal kernel/root-closed authority. This
    /// performs only an exact special-class unlink; it confers no authority.
    pub(crate) fn unlink_pinned_fifo(
        &self,
        name: &[u8],
        expected: FileIdentity,
        links: u64,
    ) -> std::io::Result<()> {
        use std::os::fd::AsRawFd;
        let native = checked_fifo_name(name)?;
        let _pin = self.open_pinned_fifo(name, expected, links)?;
        // SAFETY: actual retained parent FD and validated special FIFO basename.
        if unsafe { libc::unlinkat(self.directory.as_raw_fd(), native.as_ptr().cast(), 0) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}
