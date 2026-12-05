use super::{MemoryReservation, ResourceLimit};
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::ptr::NonNull;

impl MemoryReservation {
    pub(crate) fn bytes(self, len: usize) -> Result<ReservedBytes, ResourceLimit> {
        if len > self.remaining() {
            return Err(ResourceLimit::CeilingExceeded);
        }
        let layout = Layout::array::<u8>(len).map_err(|_| ResourceLimit::ArithmeticOverflow)?;
        let pointer = if len == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: valid layout, checked charge already retained by self.
            NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or(ResourceLimit::AllocationFailed)?
        };
        Ok(ReservedBytes {
            pointer,
            len,
            _reservation: self,
        })
    }
}

pub(crate) struct ReservedBytes {
    pointer: NonNull<u8>,
    len: usize,
    _reservation: MemoryReservation,
}
// SAFETY: uniquely owned bytes; sharing permits immutable access only.
unsafe impl Send for ReservedBytes {}
unsafe impl Sync for ReservedBytes {}
impl ReservedBytes {
    pub(crate) fn as_slice(&self) -> &[u8] {
        // SAFETY: live initialized allocation, including valid empty slice.
        unsafe { std::slice::from_raw_parts(self.pointer.as_ptr(), self.len) }
    }
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: exclusive borrow guarantees unique access to the allocation.
        unsafe { std::slice::from_raw_parts_mut(self.pointer.as_ptr(), self.len) }
    }
    #[cfg(test)]
    pub(crate) fn reserved_bytes(&self) -> usize {
        self._reservation.remaining()
    }
}
impl Drop for ReservedBytes {
    fn drop(&mut self) {
        if self.len != 0 {
            // SAFETY: original pointer/layout; reservation drops AFTER this body.
            unsafe {
                dealloc(
                    self.pointer.as_ptr(),
                    Layout::array::<u8>(self.len).expect("validated byte layout"),
                );
            }
        }
    }
}
