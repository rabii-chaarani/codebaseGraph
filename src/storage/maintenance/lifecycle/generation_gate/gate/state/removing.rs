use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::evidence::RemovalEvidence;

impl GateState {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn removing(
        evidence: RemovalEvidence<'_>,
    ) -> Self {
        let origin = evidence.records.origin;
        Self::Removing {
            generation: origin.generation,
            len: origin.generation_len,
            directory: origin.directory,
            origin: origin.receipt,
            final_record: evidence.records.final_record.receipt,
            proof_digest: evidence.proof_digest,
        }
    }
}
