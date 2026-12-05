use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

use super::record::Record;

mod read;

pub(super) use read::observe;

pub(in crate::storage::maintenance_generation_engine::plan::completed) struct VerifiedCompletion {
    pub(in crate::storage::maintenance_generation_engine::plan::completed) record: Record,
    pub(in crate::storage::maintenance_generation_engine::plan::completed) proof:
        MemoryBox<[u8; GENERATION_PROOF_BYTES]>,
    pub(in crate::storage::maintenance_generation_engine::plan::completed) generation: [u8; 128],
    pub(in crate::storage::maintenance_generation_engine::plan::completed) generation_len: u8,
}
