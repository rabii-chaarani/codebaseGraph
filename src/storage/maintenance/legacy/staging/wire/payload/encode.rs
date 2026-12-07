use super::super::number::put64;
use super::super::seal::finish;
use super::{StagingPayloadCertificate, STAGING_PAYLOAD_BYTES};

impl StagingPayloadCertificate {
    pub(crate) fn encode(&self, out: &mut [u8; STAGING_PAYLOAD_BYTES]) {
        self.row.encode(out);
        out[..8].copy_from_slice(b"CGLGSP01");
        out[400..528].fill(0);
        out[400..432].copy_from_slice(&self.digest);
        put64(&mut out[432..], self.rows);
        out[440..472].copy_from_slice(&self.witness_chain);
        out[472..504].copy_from_slice(&self.source_context);
        finish(out);
    }
}
