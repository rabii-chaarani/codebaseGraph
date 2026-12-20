mod contains;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod mac;

#[cfg(windows)]
mod windows;

use super::RootedDirectory;
use std::io;

type EntryBuffer = [u8; 4096];
type VisitResult = io::Result<()>;

/// Fixed-buffer native directory streaming. Names are borrowed only for the
/// callback; there is no retained union/catalog, libc DIR or child-path join.
impl RootedDirectory {
    pub(crate) fn visit_entries(
        &self,
        bytes: &mut EntryBuffer,
        visit: &mut impl FnMut(&[u8]) -> VisitResult,
    ) -> VisitResult {
        self.visit_entries_filtered(bytes, false, visit)
    }
    /// Advisory directory hints avoid opening every regular payload while
    /// looking up a workspace parent. Callers still open and verify directories.
    pub(crate) fn visit_directories(
        &self,
        bytes: &mut EntryBuffer,
        visit: &mut impl FnMut(&[u8]) -> VisitResult,
    ) -> VisitResult {
        self.visit_entries_filtered(bytes, true, visit)
    }
    fn visit_entries_filtered(
        &self,
        bytes: &mut EntryBuffer,
        directories_only: bool,
        visit: &mut impl FnMut(&[u8]) -> VisitResult,
    ) -> VisitResult {
        #[cfg(target_os = "linux")]
        return linux::visit_entries(&self.directory, bytes, directories_only, visit);
        #[cfg(target_os = "macos")]
        return mac::visit_entries(self, bytes, directories_only, visit);
        #[cfg(windows)]
        {
            let _ = directories_only;
            windows::visit_entries(self, bytes, visit)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        Err(io::ErrorKind::Unsupported.into())
    }
}

fn child_name(name: &[u8]) -> bool {
    name != b"." && name != b".."
}
