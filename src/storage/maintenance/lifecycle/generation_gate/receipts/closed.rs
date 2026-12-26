use super::{evidence::RemovalEvidence, final_record::Final, origin::model::Origin};

#[derive(Clone, Copy)]
pub(crate) struct ClosedReceipts {
    pub(crate) origin: Origin,
    pub(crate) final_record: Final,
}

impl ClosedReceipts {
    pub(crate) fn removal(&self, proof_digest: [u8; 32]) -> RemovalEvidence<'_> {
        RemovalEvidence {
            records: self,
            proof_digest,
        }
    }
}
