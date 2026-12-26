use super::super::identity::put_id;
use super::super::number::put64;
use super::super::seal::finish;
use super::super::spans;
use super::{StagingRowWitness, STAGING_ROW_BYTES};

impl StagingRowWitness {
    pub(crate) fn encode(&self, out: &mut [u8; STAGING_ROW_BYTES]) {
        out.fill(0);
        out[..8].copy_from_slice(b"CGLGSR01");
        out[8] = self.profile.kind.wire_code();
        out[9] = self.profile.table;
        out[10] = self.profile.from;
        out[11] = self.profile.to;
        out[12] = self.name_len;
        put64(&mut out[16..], self.profile.chunk);
        out[32..287].copy_from_slice(&self.name);
        put_id(&mut out[288..304], self.parent);
        self.stamp
            .encode_checkpoint((&mut out[304..384]).try_into().unwrap());
        put64(&mut out[384..], self.ordinal);
        spans::encode(&mut out[400..528], &self.fields);
        finish(out);
    }
}
