use super::LegacyCheckpoint;
use crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch;

impl LegacyCheckpoint {
    pub(crate) fn source_epoch(&self) -> &ReferenceEpoch {
        &self.expected
    }
    #[cfg(test)]
    pub(crate) fn certified_cache_count(&self) -> u64 {
        self.count
    }
}
