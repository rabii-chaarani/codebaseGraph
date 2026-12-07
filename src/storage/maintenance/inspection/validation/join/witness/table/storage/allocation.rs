use crate::storage::maintenance::inspection::validation::{
    CleanupMemory, ResourceLimit, ValidationIssue,
};

use super::super::super::budget;
use super::{Cell, WitnessSlot, WitnessTable};

impl<K: Copy> WitnessTable<K> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn new(
        memory: &CleanupMemory,
        capacity: usize,
    ) -> Result<Self, ValidationIssue> {
        let layout = budget::layout::<K>(capacity)?;
        let charge = memory.reserve(layout.size())?;
        // SAFETY: the exact typed layout is precharged; every slot is initialized
        // before reading and no references escape table mutation or disposal.
        let pointer =
            std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<WitnessSlot<K>>())
                .ok_or(ValidationIssue::Resource(ResourceLimit::AllocationFailed))?;
        let mut table = Self {
            pointer,
            capacity,
            layout,
            probes: Cell::new(0),
            _charge: charge,
        };
        table.clear();
        Ok(table)
    }
}

impl<K: Copy> Drop for WitnessTable<K> {
    fn drop(&mut self) {
        // SAFETY: this owner holds the original pointer and exact allocation
        // layout; Copy slots need no element drops. The charge drops afterward.
        unsafe {
            std::alloc::dealloc(self.pointer.as_ptr().cast(), self.layout);
        }
    }
}
