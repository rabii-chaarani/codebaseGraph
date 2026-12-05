use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_generations::removal::PreparedGenerationRootRemoval;

use super::super::super::work::action::RootAction;
use super::super::super::work::ready::pending_work;
use super::super::super::work::ready::PlannedWork;
use super::{receipt, CompletionEvidence};

pub(in crate::storage::maintenance_generation_engine::plan) fn build(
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
