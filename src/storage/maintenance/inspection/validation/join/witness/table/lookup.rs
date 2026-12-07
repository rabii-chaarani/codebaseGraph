use crate::storage::maintenance::inspection::validation::{
    ReplayWitnesses, ValidationIssue, WitnessEvent,
};

use super::super::source::Input;
use super::WitnessTable;

impl<K: Copy> WitnessTable<K> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn find<
        R: ReplayWitnesses<Key = K> + ?Sized,
    >(
        &self,
        input: &Input<'_, R>,
        event: WitnessEvent<K>,
        hash: [u8; 32],
    ) -> Result<Result<usize, usize>, ValidationIssue> {
        let key = event.fields[0].ok_or(ValidationIssue::Schema)?;
        let start =
            (u64::from_le_bytes(hash[..8].try_into().unwrap()) % self.capacity as u64) as usize;
        for delta in 0..self.capacity {
            self.probe()?;
            let index = (start + delta) % self.capacity;
            let slot = self.get(index);
            let Some(previous) = slot.key else {
                return Ok(Err(index));
            };
            if slot.domain == event.domain && slot.hash == hash && input.equal(previous, key)? {
                return Ok(Ok(index));
            }
        }
        Ok(Err(self.capacity))
    }

    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn probe(
        &self,
    ) -> Result<(), ValidationIssue> {
        self.probes.set(
            self.probes
                .get()
                .checked_add(1)
                .ok_or(ValidationIssue::Overflow)?,
        );
        Ok(())
    }
}
