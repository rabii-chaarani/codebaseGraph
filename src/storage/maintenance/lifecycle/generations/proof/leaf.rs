use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::count::PAYLOADS;
use crate::storage::maintenance::lifecycle::generation_gate::wire::fingerprint::digest;

use super::records::BoundProof;

impl BoundProof<'_> {
    pub(in crate::storage::maintenance::lifecycle::generations) fn leaf(
        &self,
        index: usize,
    ) -> Option<(FileIdentity, u64, [u8; 32])> {
        if index < PAYLOADS {
            let bound = self.records.origin.leaves[index]?;
            return Some((bound.id, bound.len, bound.hash));
        }
        let (id, bytes) = self.receipt(index);
        Some((id, bytes.len() as u64, digest(bytes)))
    }

    pub(in crate::storage::maintenance::lifecycle::generations) fn receipt(
        &self,
        index: usize,
    ) -> (FileIdentity, &[u8]) {
        if index == PAYLOADS {
            (self.records.origin.receipt, self.images.origin)
        } else {
            (self.records.final_record.receipt, self.images.final_record)
        }
    }
}
