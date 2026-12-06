use super::super::super::proof::advisory::ExactProof;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::control::Control;
use super::super::super::control::LEAF_INTENT;
use super::super::super::work::metadata::prepare_work;
use super::super::super::work::ready::PlannedWork;

mod image;

#[inline(never)]
pub(super) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: Control,
    prepared: &ExactProof,
    memory: &CleanupMemory,
) -> PlannedWork {
    let proof = image::prepare(
        prepared.encode(),
        control.source_epoch,
        control.proof_digest,
        metadata.stream_len(),
        memory,
    )?;
    control.stage = LEAF_INTENT;
    prepare_work(metadata, &control.encode(), Some(proof), false, memory)
}
