use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_generations::inventory::GenerationInventory;

pub(super) struct Selection {
    pub(super) inventory: MemoryBox<GenerationInventory>,
    pub(super) current: FixedFileStamp,
    pub(super) selected: usize,
    pub(super) detached: Option<[u8; 73]>,
    pub(super) receipts: [Option<FixedFileStamp>; 2],
}
