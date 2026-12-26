use crate::storage::maintenance::inspection::validation::MemoryReservation;

use std::cell::Cell;

mod aggregate;
mod lookup;
mod slot;
mod storage;
mod verify;

pub(super) use slot::WitnessSlot;

pub(super) struct WitnessTable<K: Copy> {
    pointer: std::ptr::NonNull<WitnessSlot<K>>,
    pub(super) capacity: usize,
    layout: std::alloc::Layout,
    pub(super) probes: Cell<u64>,
    _charge: MemoryReservation,
}
