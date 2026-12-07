use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::write::write;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

use super::GenerationInventory;

impl GenerationInventory {
    /// Facts to persist as a complete, digest-bound cohort prefix BEFORE the
    /// first leaf detaches. These bytes carry no mutation authority themselves.
    pub(crate) fn encode_proof(&self) -> [u8; GENERATION_PROOF_BYTES] {
        let mut bytes = [0; GENERATION_PROOF_BYTES];
        bytes[..8].copy_from_slice(b"CGGPR001");
        bytes[8..16].copy_from_slice(&self.source_epoch.to_le_bytes());
        bytes[32..32 + self.receipts.images.origin.len()]
            .copy_from_slice(&self.receipts.images.origin);
        bytes[2080..2080 + self.receipts.images.final_record.len()]
            .copy_from_slice(&self.receipts.images.final_record);
        write(&mut bytes);
        bytes
    }
}
