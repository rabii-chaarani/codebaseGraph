use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use crate::storage::maintenance::lifecycle::generations::leaf::PreparedGeneration;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::super::control::Control;
use super::super::super::super::control::{DETACHED, LEAF_INTENT};
use super::super::super::super::work::ready::PlannedWork;
use super::super::super::super::work::{leaf, metadata::prepare_work};

pub(super) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: Control,
    prepared: MemoryBox<PreparedGeneration>,
    tombstone: [u8; 73],
    detached: bool,
    memory: &CleanupMemory,
) -> PlannedWork {
    if detached {
        if control.stage == LEAF_INTENT {
            // Recover the rename-before-control cut by recording the verified tombstone.
            control.stage = DETACHED;
            return prepare_work(metadata, &control.encode(), None, false, memory);
        }
        control.selected += 1;
        control.stage = LEAF_INTENT;
    } else {
        control.stage = DETACHED;
    }

    leaf::prepare(
        metadata,
        &control.encode(),
        prepared,
        tombstone,
        detached,
        memory,
    )
}

pub(super) fn after_unlink(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: Control,
    memory: &CleanupMemory,
) -> PlannedWork {
    control.stage = LEAF_INTENT;
    control.selected += 1;
    prepare_work(metadata, &control.encode(), None, false, memory)
}
