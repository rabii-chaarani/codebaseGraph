use super::{receipt::SuccessorReceipt, Successor};
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::source::FinalSource;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::owner::OriginOwner;
use sha2::{Digest, Sha256};

impl Successor {
    pub(in crate::storage::maintenance::lifecycle::generations::publication) fn from_origin(
        origin: FinalSource,
        owner: OriginOwner,
        bytes: &[u8],
    ) -> Self {
        Self {
            owner,
            receipt: SuccessorReceipt {
                generation: origin.generation,
                generation_len: origin.generation_len,
                directory: origin.directory,
                origin: origin.receipt,
                digest: Sha256::digest(bytes).into(),
            },
        }
    }
}
