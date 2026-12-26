mod errors;
mod rows;

use super::super::super::{validation, CleanupMemory, ValidationIssue};
use super::{keys::StagingKey, ReplayStagingCertificates, StagingWitnesses};
use validation::WitnessEvent;

impl<R: ReplayStagingCertificates + ?Sized> validation::ReplayWitnesses
    for StagingWitnesses<'_, R>
{
    type Key = StagingKey;

    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(WitnessEvent<StagingKey>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        self.replay_rows(memory, emit)
    }

    fn hash(
        &self,
        key: StagingKey,
        domain: u64,
        memory: &CleanupMemory,
    ) -> Result<[u8; 32], ValidationIssue> {
        self.key_hash(key, domain, memory)
    }

    fn compare(
        &self,
        left: StagingKey,
        right: StagingKey,
        memory: &CleanupMemory,
    ) -> Result<std::cmp::Ordering, ValidationIssue> {
        self.key_compare(left, right, memory)
    }

    fn empty(&self, key: StagingKey, memory: &CleanupMemory) -> Result<bool, ValidationIssue> {
        self.equals(key, b"", memory)
    }
}
