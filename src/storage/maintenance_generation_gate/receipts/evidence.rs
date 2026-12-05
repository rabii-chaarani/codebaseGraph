use crate::storage::maintenance_generation_gate::receipts::final_record::Final;
use crate::storage::maintenance_generation_gate::receipts::origin::model::Origin;

/// The independently verified receipt pair and its retirement proof fingerprint.
#[derive(Clone, Copy)]
pub(crate) struct RemovalEvidence<'a> {
    pub(crate) origin: &'a Origin,
    pub(crate) final_record: &'a Final,
    pub(crate) proof_digest: [u8; 32],
}

impl<'a> RemovalEvidence<'a> {
    pub(crate) fn new(origin: &'a Origin, final_record: &'a Final, proof_digest: [u8; 32]) -> Self {
        Self {
            origin,
            final_record,
            proof_digest,
        }
    }
}
