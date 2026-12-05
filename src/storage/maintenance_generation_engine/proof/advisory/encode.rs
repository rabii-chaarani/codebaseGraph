use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

use super::ExactProof;

impl ExactProof {
    pub(in crate::storage::maintenance_generation_engine) fn encode(
        &self,
    ) -> [u8; GENERATION_PROOF_BYTES] {
        self.0.inventory().encode_proof()
    }
}
