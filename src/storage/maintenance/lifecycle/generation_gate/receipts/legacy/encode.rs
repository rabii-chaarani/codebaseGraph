use crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyFinal;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::write::write as seal_write;

mod identities;

impl LegacyFinal {
    pub(crate) fn encode(self) -> [u8; 1024] {
        let mut b = [0; 1024];
        b[..8].copy_from_slice(b"CGLEGF01");
        b[8..16].copy_from_slice(&1u64.to_le_bytes());
        b[16] = self.generation_len;
        b[17] = self.successor_len;
        b[32..160].copy_from_slice(&self.generation);
        b[160..288].copy_from_slice(&self.successor_id);
        identities::write(&mut b, &self);
        b[352..384].copy_from_slice(&self.scope.incarnation);
        b[528..536].copy_from_slice(&self.database.len.to_le_bytes());
        b[536..568].copy_from_slice(&self.database.stamp_digest);
        b[584..592].copy_from_slice(&self.manifest.len.to_le_bytes());
        b[592..624].copy_from_slice(&self.manifest.stamp_digest);
        b[656..688].copy_from_slice(&self.successor_digest);
        b[688..720].copy_from_slice(&self.operation);
        if let Some(id) = self.native_lock {
            b[720] = 1;
            id_put(&mut b[728..744], id);
        }
        seal_write(&mut b);
        b
    }
}
