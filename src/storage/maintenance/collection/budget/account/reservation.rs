#[cfg(test)]
mod tests;

use super::CleanupMemory;
use std::sync::atomic::Ordering;

pub(crate) struct MemoryReservation {
    pub(super) memory: CleanupMemory,
    pub(super) bytes: usize,
}
impl MemoryReservation {
    pub(crate) fn remaining(&self) -> usize {
        // Allocations can consume less than a previously charged allowance.
        self.bytes
    }
}
impl Drop for MemoryReservation {
    fn drop(&mut self) {
        // The account remains live until the reservation field is released.
        self.memory
            .account()
            .used
            .fetch_sub(self.bytes, Ordering::AcqRel);
    }
}
