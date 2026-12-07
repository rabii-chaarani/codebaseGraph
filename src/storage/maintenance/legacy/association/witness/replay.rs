use super::Witnesses;

mod events;
mod key_read;
use crate::storage::maintenance::legacy::association::{
    CleanupMemory, ReplayWitnesses, ValidationIssue, WitnessEvent, WitnessKey,
};
use std::cmp::Ordering;

impl ReplayWitnesses for Witnesses<'_> {
    type Key = WitnessKey;

    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(WitnessEvent<Self::Key>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        events::replay(self, memory, emit)
    }

    fn hash(
        &self,
        key: Self::Key,
        domain: u64,
        memory: &CleanupMemory,
    ) -> Result<[u8; 32], ValidationIssue> {
        key_read::hash(self, key, domain, memory)
    }
    fn compare(
        &self,
        left: Self::Key,
        right: Self::Key,
        memory: &CleanupMemory,
    ) -> Result<Ordering, ValidationIssue> {
        self.compare_keys(left, right, memory)
    }
    fn empty(&self, key: Self::Key, memory: &CleanupMemory) -> Result<bool, ValidationIssue> {
        key_read::empty(self, key, memory)
    }
}
