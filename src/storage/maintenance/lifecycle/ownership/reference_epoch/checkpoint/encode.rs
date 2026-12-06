use super::super::super::ReferenceEpoch;
use super::{identities, MAGIC};

impl ReferenceEpoch {
    /// Write the epoch facts consumed by the surrounding journal.
    pub(crate) fn encode_checkpoint(&self, out: &mut [u8; 512]) {
        out.fill(0);
        let record = &self.record;
        out[..8].copy_from_slice(MAGIC);
        out[8..12].copy_from_slice(&record.version.to_le_bytes());
        out[12] = record.scope.kind;
        out[13] = u8::from(record.covered);
        out[14] = u8::from(record.scope.reference_roots[0].is_some());
        out[15] = u8::from(record.scope.reference_roots[1].is_some());
        out[16..24].copy_from_slice(&record.counter.to_le_bytes());
        write_identities(self, out);
        out[184..216].copy_from_slice(&record.use_incarnation);
        out[216..248].copy_from_slice(&record.incarnation);
        out[248..280].copy_from_slice(&record.scope.address);
    }
}

fn write_identities(epoch: &ReferenceEpoch, out: &mut [u8; 512]) {
    let record = &epoch.record;
    for (index, identity) in [
        Some(epoch.file),
        Some(record.root),
        Some(record.use_lock),
        Some(record.cohort),
        Some(record.scope.destination),
        Some(record.scope.writer),
        Some(record.activity),
        Some(record.serial),
        record.scope.reference_roots[0],
        record.scope.reference_roots[1],
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(identity) = identity {
            identities::write(out, index, identity);
        }
    }
}
