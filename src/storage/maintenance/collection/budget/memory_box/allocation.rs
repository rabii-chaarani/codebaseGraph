use super::MemoryBox;
use std::alloc::{alloc, Layout};
use std::ptr::NonNull;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

impl<T> MemoryBox<T> {
    /// Allocate charged storage without constructing a large value on stack.
    pub(crate) fn new_uninit(
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<std::mem::MaybeUninit<T>>, ResourceLimit> {
        let layout = Layout::new::<T>();
        let reservation = memory.reserve(layout.size())?;
        Self::new_uninit_reserved(reservation)
    }
    /// Reuse a caller's retained layout allowance without charging a second
    /// pool or first constructing the pointee in a by-value stack frame.
    pub(crate) fn new_uninit_reserved(
        reservation: MemoryReservation,
    ) -> Result<MemoryBox<std::mem::MaybeUninit<T>>, ResourceLimit> {
        let layout = Layout::new::<T>();
        if reservation.remaining() < layout.size() {
            return Err(ResourceLimit::CeilingExceeded);
        }
        let pointer = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: exact nonzero allocation, null checked before ownership.
            NonNull::new(unsafe { alloc(layout) }.cast::<std::mem::MaybeUninit<T>>())
                .ok_or(ResourceLimit::AllocationFailed)?
        };
        Ok(MemoryBox {
            pointer,
            _reservation: reservation,
        })
    }
    pub(crate) fn new(value: T, memory: &CleanupMemory) -> Result<Self, ResourceLimit> {
        let mut boxed = Self::new_uninit(memory)?;
        boxed.write(value);
        // SAFETY: the write initialized the sole owned pointee.
        Ok(unsafe { boxed.assume_init() })
    }
}
