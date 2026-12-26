use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MemoryBox},
    lifecycle::{admission::PreparedPrivateMetadata, generations::leaf::PreparedGeneration},
};

use super::action::{Action, LeafAction};
use super::ready::{pending_work, PlannedWork};
use super::update::update;

pub(in crate::storage::maintenance::collection::generation_engine) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    wire: &[u8],
    prepared: MemoryBox<PreparedGeneration>,
    tombstone: [u8; 73],
    detached: bool,
    memory: &CleanupMemory,
) -> PlannedWork {
    let next = update(&metadata, wire, memory)?;

    pending_work(
        Action::Leaf(LeafAction {
            prepared,
            metadata,
            update: next,
            tombstone,
            detached,
        }),
        memory,
    )
}
