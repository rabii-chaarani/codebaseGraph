use super::ActiveSourceSnapshot;
use crate::storage::maintenance_legacy_association::LegacyCheckpoint;
use sha2::{Digest, Sha256};

impl ActiveSourceSnapshot {
    pub(in crate::storage::maintenance_legacy_stream::source) fn matches_snapshot(
        &self,
        cp: &LegacyCheckpoint,
    ) -> bool {
        let mut epoch = [0; 512];
        cp.source_epoch().encode_checkpoint(&mut epoch);
        cp.matches_closed_source(Some(self.database), Some(self.manifest), self.cache)
            && <[u8; 32]>::from(Sha256::digest(epoch)) == self.epoch
    }
}
