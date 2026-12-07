use super::super::identity::put_id;
use super::super::number::put64;
use super::super::seal::finish;
use super::super::spans;
use super::{StagingProjectionCheckpoint, STAGING_CHECKPOINT_BYTES};

impl StagingProjectionCheckpoint {
    pub(crate) fn encode(&self, out: &mut [u8; STAGING_CHECKPOINT_BYTES]) {
        out.fill(0);
        out[..8].copy_from_slice(b"CGSTGP01");
        out[8] = self.stage;
        out[9] = self.row.name_len;
        out[10] = self.row.profile.kind.wire_code();
        out[11] = self.row.profile.table;
        out[12] = self.row.profile.from;
        out[13] = self.row.profile.to;
        put64(&mut out[16..], self.row.profile.chunk);
        put64(&mut out[24..], self.next);
        out[32..287].copy_from_slice(&self.row.name);
        put_id(&mut out[288..304], self.row.parent);
        self.row
            .stamp
            .encode_checkpoint((&mut out[304..384]).try_into().unwrap());
        out[384..416].copy_from_slice(&self.source_context);
        put64(&mut out[416..], self.rows);
        out[424..456].copy_from_slice(&self.chain);
        spans::encode(&mut out[456..504], &self.previous);
        finish(out);
    }
}
