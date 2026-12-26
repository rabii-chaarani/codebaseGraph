use super::{Account, CleanupMemory};
use std::alloc::{dealloc, Layout};
use std::sync::atomic::{fence, Ordering};

impl Clone for CleanupMemory {
    fn clone(&self) -> Self {
        if self.account().references.fetch_add(1, Ordering::Relaxed) >= isize::MAX as usize {
            std::process::abort();
        }
        Self {
            account: self.account,
        }
    }
}
impl Drop for CleanupMemory {
    fn drop(&mut self) {
        if self.account().references.fetch_sub(1, Ordering::Release) == 1 {
            fence(Ordering::Acquire);
            // SAFETY: the last reference owns the initialized allocation.
            unsafe {
                std::ptr::drop_in_place(self.account.as_ptr());
                dealloc(self.account.as_ptr().cast(), Layout::new::<Account>());
            }
        }
    }
}
