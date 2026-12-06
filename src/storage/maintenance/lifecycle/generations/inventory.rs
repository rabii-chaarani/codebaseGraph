use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::archive::GenerationReceipts;

use super::names::count::MAX_GENERATION_LEAVES;
use leaf::GenerationLeaf;

pub(super) mod allocate;
mod encode;
pub(super) mod evidence_error;
pub(crate) mod leaf;
pub(super) mod payload_error;

#[derive(Clone, Copy)]
pub(crate) struct GenerationInventory {
    pub(crate) source_epoch: u64,
    pub(crate) managed: FileIdentity,
    pub(crate) directory: FileIdentity,
    pub(crate) generation_id: [u8; 128],
    pub(crate) generation_len: u8,
    pub(crate) leaves: [Option<GenerationLeaf>; MAX_GENERATION_LEAVES],
    pub(super) receipts: GenerationReceipts,
}
