use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

use super::super::super::proof::read_proof;
use super::super::super::work::metadata::prepare_work;
use super::super::super::work::ready::PlannedWork;
use crate::storage::maintenance::MaintenanceCursor;

#[inline(never)]
pub(super) fn prepare(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    cursor: &MaintenanceCursor,
    proof_digest: [u8; 32],
    memory: &CleanupMemory,
) -> PlannedWork {
    // The reset intent is published only after real durable cohort Done.
    // Preserve any nonmatching/foreign tail rather than truncate it.
    if metadata.stream_len() == 0 {
        return prepare_work(metadata, &cursor.encode(), None, false, memory);
    }
    let _proof = read_proof(&metadata, proof_digest, memory)?;
    prepare_work(metadata, &cursor.encode(), None, true, memory)
}
