use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

use super::action::{Action, MetadataAction};
use super::ready::{pending_work, PlannedWork};
use super::update::update;

pub(in crate::storage::maintenance::collection::generation_engine) fn prepare_work(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    bytes: &[u8],
    append: Option<MemoryBox<[u8; GENERATION_PROOF_BYTES]>>,
    reset: bool,
    memory: &CleanupMemory,
) -> PlannedWork {
    let update = update(&metadata, bytes, memory)?;
    from_update(metadata, update, append, reset, memory)
}

pub(in crate::storage::maintenance::collection::generation_engine) fn from_update(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    update: MemoryBox<PreparedControlUpdate>,
    append: Option<MemoryBox<[u8; GENERATION_PROOF_BYTES]>>,
    reset: bool,
    memory: &CleanupMemory,
) -> PlannedWork {
    pending_work(
        Action::Metadata(MetadataAction {
            metadata,
            update,
            append,
            reset,
        }),
        memory,
    )
}
