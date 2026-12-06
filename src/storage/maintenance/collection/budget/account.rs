mod ownership;
mod reservation;
mod take;

#[cfg(test)]
mod tests;

pub(crate) use self::reservation::MemoryReservation;

use super::ResourceLimit;
use std::alloc::{alloc, Layout};
use std::ptr::NonNull;
use std::sync::atomic::AtomicUsize;

struct Account {
    references: AtomicUsize,
    limit: usize,
    used: AtomicUsize,
    peak: AtomicUsize,
}

/// One explicit, fallible, exactly laid-out shared allocation. Clones allocate
/// nothing; reservations retain this allocation until their last release.
pub(crate) struct CleanupMemory {
    account: NonNull<Account>,
}
// SAFETY: the pointer remains alive through atomic reference counting, and all
// mutable shared fields are atomic. The limit never changes after construction.
unsafe impl Send for CleanupMemory {}
unsafe impl Sync for CleanupMemory {}

impl CleanupMemory {
    pub(crate) fn new(limit: usize) -> Result<Self, ResourceLimit> {
        let layout = Layout::new::<Account>();
        if limit < layout.size() {
            return Err(ResourceLimit::CeilingExceeded);
        }
        // SAFETY: valid nonzero layout; null is handled before initialization.
        let account = NonNull::new(unsafe { alloc(layout) }.cast::<Account>())
            .ok_or(ResourceLimit::AllocationFailed)?;
        // SAFETY: this allocation is uniquely owned and large/aligned enough.
        unsafe {
            account.as_ptr().write(Account {
                references: AtomicUsize::new(1),
                limit,
                used: AtomicUsize::new(layout.size()),
                peak: AtomicUsize::new(layout.size()),
            });
        }
        Ok(Self { account })
    }

    fn account(&self) -> &Account {
        // SAFETY: every handle retains one live account reference.
        unsafe { self.account.as_ref() }
    }
}
