use crate::storage::maintenance::lifecycle::generations::removal::PreparedGenerationRootRemoval;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

use super::super::super::work::action::RootAction;
use super::super::super::work::ready::pending_work;
use super::super::super::work::ready::PlannedWork;
use super::{receipt, CompletionEvidence};

pub(in crate::storage::maintenance::collection::generation_engine::plan) fn build(
    prepared: MemoryBox<PreparedGenerationRootRemoval>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    scope: &RootOriginBinding,
    evidence: CompletionEvidence<'_>,
    memory: &CleanupMemory,
) -> PlannedWork {
    let completion = receipt::prepare(&metadata, scope, evidence, memory)?;

    pending_work(
        RootAction {
            prepared,
            metadata,
            completion,
        },
        memory,
    )
}
