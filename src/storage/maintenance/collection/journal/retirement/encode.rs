use super::{scope, RetirementLeaf, RETIREMENT_FRAME_BYTES};
use crate::storage::maintenance::collection::journal::record;

impl RetirementLeaf {
    pub(crate) fn encode(&self) -> [u8; RETIREMENT_FRAME_BYTES] {
        let mut b = [0; RETIREMENT_FRAME_BYTES];
        b[..8].copy_from_slice(b"CGLEAF01");
        b[8] = self.stage as u8;
        b[16..24].copy_from_slice(&self.source_epoch.to_le_bytes());
        b[24..32].copy_from_slice(&self.stage_generation.to_le_bytes());
        b[32..40].copy_from_slice(&self.stream_offset.to_le_bytes());
        b[40..72].copy_from_slice(&self.key);
        for (i, id) in [self.directory, self.payload, self.receipt]
            .iter()
            .enumerate()
        {
            record::write_identity(&mut b, 72 + i * 16, *id);
        }
        scope::encode(&mut b, &self.scope);
        b[216..248].copy_from_slice(&self.operation);
        b[248..256].copy_from_slice(&self.byte_len.to_le_bytes());
        b[256..288].copy_from_slice(&self.digest);
        b[288] = u8::from(self.directory_created);
        b[289..321].copy_from_slice(&self.receipt_digest);
        b[321] = self.source_kind;
        b[322..456].copy_from_slice(&self.source_name);
        record::seal(&mut b);
        b
    }
}
