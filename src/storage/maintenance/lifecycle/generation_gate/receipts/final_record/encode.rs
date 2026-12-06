use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::format::FINAL_BYTES;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::Final;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::write::write as seal_write;

impl Final {
    pub(crate) fn encode(self) -> [u8; FINAL_BYTES] {
        let mut b = [0; FINAL_BYTES];
        b[..8].copy_from_slice(b"CGFINAL1");
        b[8..16].copy_from_slice(&1u64.to_le_bytes());
        b[16] = self.generation_len;
        b[32..160].copy_from_slice(&self.generation);
        for (o, id) in [
            (160, self.managed),
            (176, self.directory),
            (192, self.origin),
            (240, self.receipt),
            (256, self.successor),
            (272, self.successor_origin),
        ] {
            id_put(&mut b[o..o + 16], id);
        }
        b[208..240].copy_from_slice(&self.origin_digest);
        b[288] = self.successor_len;
        b[296..424].copy_from_slice(&self.successor_id);
        b[424..456].copy_from_slice(&self.successor_digest);
        seal_write(&mut b);
        b
    }
}
