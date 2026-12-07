use crate::storage::maintenance::inspection::validation::{ReplayWitnesses, ValidationIssue};

use super::super::source::Input;
use super::{WitnessSlot, WitnessTable};

mod row;

impl<K: Copy> WitnessTable<K> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn verify<
        R: ReplayWitnesses<Key = K> + ?Sized,
    >(
        &self,
        input: &Input<'_, R>,
    ) -> Result<(), ValidationIssue> {
        for index in 0..self.capacity {
            let slot = self.get(index);
            if slot.key.is_some() {
                row::require(input, slot)?;
            }
        }
        Ok(())
    }
}
