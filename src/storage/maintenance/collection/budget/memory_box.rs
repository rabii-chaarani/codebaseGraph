mod allocation;
mod transfer;

use super::MemoryReservation;
use std::alloc::{dealloc, Layout};
use std::ptr::NonNull;

/// Fallible, exactly laid-out owned state. Its pointee drops before the shared
/// reservation is released. This keeps large prepared values out of repeatedly
/// copied Result/Option frames without using a second accounting pool.
pub(crate) struct MemoryBox<T> {
    pointer: NonNull<T>,
    _reservation: MemoryReservation,
}
// SAFETY: the allocation has one owner; borrowing follows ordinary T rules.
unsafe impl<T: Send> Send for MemoryBox<T> {}
unsafe impl<T: Sync> Sync for MemoryBox<T> {}
impl<T> std::ops::Deref for MemoryBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: initialized pointee remains alive for this owner's lifetime.
        unsafe { self.pointer.as_ref() }
    }
}
impl<T> std::ops::DerefMut for MemoryBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: unique owner and exclusive borrow prevent aliased mutation.
        unsafe { self.pointer.as_mut() }
    }
}
impl<T> Drop for MemoryBox<T> {
    fn drop(&mut self) {
        struct Allocation<T>(NonNull<T>);
        impl<T> Drop for Allocation<T> {
            fn drop(&mut self) {
                let layout = Layout::new::<T>();
                if layout.size() != 0 {
                    // SAFETY: original pointer/layout, freed exactly once.
                    unsafe { dealloc(self.0.as_ptr().cast(), layout) };
                }
            }
        }
        // The local guard deallocates on both normal completion and unwinding,
        // before the reservation field drops. T's destructor runs exactly once.
        let _allocation = Allocation(self.pointer);
        // SAFETY: this owner holds the live, uniquely owned initialized T.
        unsafe { std::ptr::drop_in_place(self.pointer.as_ptr()) };
    }
}
