use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

use super::record::Record;

mod read;

pub(super) use read::observe;

pub(in crate::storage::maintenance::collection::generation_engine::plan::completed) struct VerifiedCompletion
{
    pub(in crate::storage::maintenance::collection::generation_engine::plan::completed) record:
        Record,
    pub(in crate::storage::maintenance::collection::generation_engine::plan::completed) proof:
        MemoryBox<[u8; GENERATION_PROOF_BYTES]>,
    pub(in crate::storage::maintenance::collection::generation_engine::plan::completed) generation:
        [u8; 128],
    pub(in crate::storage::maintenance::collection::generation_engine::plan::completed) generation_len:
        u8,
}
