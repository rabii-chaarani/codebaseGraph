use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

use super::ExactProof;

impl ExactProof {
    pub(in crate::storage::maintenance::collection::generation_engine) fn encode(
        &self,
    ) -> [u8; GENERATION_PROOF_BYTES] {
        self.0.inventory().encode_proof()
    }
}
