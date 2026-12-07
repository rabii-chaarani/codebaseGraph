use super::{LegacyCheckpoint, LEGACY_CHECKPOINT_BYTES};
use crate::storage::maintenance::legacy::association::{
    wire::{integer::put_id, integrity::checksum},
    Stage,
};

mod backup;
mod progress;

impl LegacyCheckpoint {
    pub(crate) fn encode(&self, out: &mut [u8; LEGACY_CHECKPOINT_BYTES]) {
        out.fill(0);
        out[..8].copy_from_slice(b"CGLGCP01");
        out[8] = match self.stage {
            Stage::Catalog => 0,
            Stage::Caches => 1,
            Stage::Join => 2,
            Stage::Done => 3,
        };
        out[9] = u8::from(self.loader_usable);
        out[10] = u8::from(self.previous.is_some());
        self.expected
            .encode_checkpoint((&mut out[16..528]).try_into().unwrap());
        self.database
            .encode_checkpoint((&mut out[528..608]).try_into().unwrap());
        self.manifest
            .encode_checkpoint((&mut out[608..688]).try_into().unwrap());
        put_id(&mut out[688..704], self.cache_root);
        out[704..736].copy_from_slice(&self.context);
        progress::write(out, self);
        put_id(&mut out[880..896], self.repository_identity);
        if let Some(backup) = self.backup {
            backup::write(out, backup);
        }
        checksum(out);
    }
}
