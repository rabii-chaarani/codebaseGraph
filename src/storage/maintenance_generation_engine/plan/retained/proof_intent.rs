use crate::storage::maintenance_admission::PreparedPrivateMetadata;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generations::PreparedGeneration;

use super::super::super::control::Control;
use super::super::super::control::LEAF_INTENT;
use super::super::super::work::metadata::prepare_work;
use super::super::super::work::ready::PlannedWork;

mod image;

#[inline(never)]
pub(super) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: Control,
    prepared: &PreparedGeneration,
    memory: &CleanupMemory,
) -> PlannedWork {
    let proof = image::prepare(
        prepared,
        control.source_epoch,
        control.proof_digest,
        metadata.stream_len(),
        memory,
    )?;
    control.stage = LEAF_INTENT;
    prepare_work(metadata, &control.encode(), Some(proof), false, memory)
}
