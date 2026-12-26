use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

/// The pointer must identify a live `RemovalScratch` allocation whose buffer fields are uninitialized.
pub(super) unsafe fn initialize(pointer: *mut RemovalScratch) {
    // SAFETY: the caller supplies the exact layout. The zeroed arrays contain only integers and bytes.
    unsafe {
        std::ptr::addr_of_mut!((*pointer).steps).write_bytes(0, 1);
        field!(pointer, count, 0);
        field!(pointer, position, 0);
        field!(pointer, recovery_end, 0);
        field!(pointer, close_end, 0);
        std::ptr::addr_of_mut!((*pointer).readback).write_bytes(0, 1);
        std::ptr::addr_of_mut!((*pointer).names).write_bytes(0, 1);
        #[cfg(test)]
        field!(pointer, fail_after, None);
    }
}
