use crate::storage::maintenance::inspection::validation::{
    ReplayWitnesses, ValidationIssue, WitnessEvent,
};

use super::super::source::Input;
use super::{WitnessSlot, WitnessTable};

mod expected;

impl<K: Copy> WitnessTable<K> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn apply<
        R: ReplayWitnesses<Key = K> + ?Sized,
    >(
        &mut self,
        input: &Input<'_, R>,
        index: usize,
        event: WitnessEvent<K>,
        hash: [u8; 32],
    ) -> Result<(), ValidationIssue> {
        let mut slot = self.get(index);
        if slot.key.is_none() {
            slot = WitnessSlot::key(event, hash)?;
        }
        if event.native {
            slot.native_count = slot
                .native_count
                .checked_add(1)
                .ok_or(ValidationIssue::Overflow)?;
            slot.native.copy_from_slice(&event.fields[1..]);
        } else {
            expected::retain(input, &mut slot, event)?;
        }
        self.put(index, slot);
        Ok(())
    }
}
