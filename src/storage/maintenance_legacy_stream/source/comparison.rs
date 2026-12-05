use crate::storage::maintenance_legacy_association::LegacyCheckpoint;
use crate::storage::maintenance_legacy_stream::source::{ActiveSourceSnapshot, StreamSource};
use sha2::{Digest, Sha256};

impl StreamSource {
    pub(in crate::storage::maintenance_legacy_stream) fn digest(&self) -> [u8; 32] {
        match self {
            Self::Closed(s) => s.context_digest(),
            Self::Active(s) => s.context_digest(),
        }
    }
    pub(in crate::storage::maintenance_legacy_stream) fn matches(
        &self,
        cp: &LegacyCheckpoint,
    ) -> bool {
        match self {
            Self::Closed(s) => {
                cp.matches_closed_source(s.database_stamp(), s.manifest_stamp(), s.cache_identity())
            }
            Self::Active(s) => s.matches_snapshot(cp),
        }
    }
}

impl ActiveSourceSnapshot {
    fn matches_snapshot(&self, cp: &LegacyCheckpoint) -> bool {
        let mut epoch = [0; 512];
        cp.source_epoch().encode_checkpoint(&mut epoch);
        cp.matches_closed_source(Some(self.database), Some(self.manifest), self.cache)
            && <[u8; 32]>::from(Sha256::digest(epoch)) == self.epoch
    }
}

impl StreamSource {
    pub(in crate::storage::maintenance_legacy_stream) fn is_closed(&self) -> bool {
        matches!(self, Self::Closed(_))
    }
}
