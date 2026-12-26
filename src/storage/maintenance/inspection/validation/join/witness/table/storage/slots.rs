use super::{WitnessSlot, WitnessTable};

impl<K: Copy> WitnessTable<K> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn clear(&mut self) {
        for i in 0..self.capacity {
            self.put(i, WitnessSlot::empty());
        }
    }
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn get(
        &self,
        i: usize,
    ) -> WitnessSlot<K> {
        assert!(i < self.capacity);
        // SAFETY: i is bounded and every allocated slot was initialized.
        unsafe { self.pointer.as_ptr().add(i).read() }
    }
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn put(
        &mut self,
        i: usize,
        row: WitnessSlot<K>,
    ) {
        assert!(i < self.capacity);
        // SAFETY: i is bounded; Copy slots own no destructors and no borrow escapes.
        unsafe {
            self.pointer.as_ptr().add(i).write(row);
        }
    }
}
