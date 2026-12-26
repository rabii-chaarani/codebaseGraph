use super::LockedFile;
use crate::storage::locks::native_lock;

impl Drop for LockedFile {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            let _ = native_lock::release(&file);
        }
    }
}
