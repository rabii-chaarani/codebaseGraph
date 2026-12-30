use super::{LegacyCacheCertificate, LEGACY_CERTIFICATE_BYTES};
use crate::storage::maintenance::legacy::association::wire::{
    integer::put_u64, integrity::checksum,
};

impl LegacyCacheCertificate {
    pub(crate) fn encode(&self, out: &mut [u8; LEGACY_CERTIFICATE_BYTES]) {
        out.fill(0);
        if let Some(len) = self.logical_len {
            out[..8].copy_from_slice(b"CGLGCF02");
            put_u64(&mut out[648..], len);
        } else {
            out[..8].copy_from_slice(b"CGLGCF01");
        }
        out[8] = u8::from(self.loader_usable);
        out[16..48].copy_from_slice(&self.key);
        self.stamp
            .encode_checkpoint((&mut out[48..128]).try_into().unwrap());
        out[128..160].copy_from_slice(&self.digest);
        for (i, fact) in self.facts.iter().enumerate() {
            let row = &mut out[160 + i * 96..256 + i * 96];
            put_u64(row, fact.domain);
            put_u64(&mut row[8..], fact.ordinal);
            for (j, span) in fact.fields.iter().enumerate() {
                put_u64(&mut row[16 + j * 16..], span.start);
                put_u64(&mut row[24 + j * 16..], span.end);
            }
        }
        put_u64(&mut out[640..], self.rows);
        checksum(out);
    }
}
