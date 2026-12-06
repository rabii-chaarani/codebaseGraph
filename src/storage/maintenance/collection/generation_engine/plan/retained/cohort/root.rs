use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::generations::removal::PreparedGenerationRootRemoval;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

use super::super::super::result::WorkResult;
use super::super::super::root_action::{self, CompletionEvidence};
use crate::storage::maintenance::MaintenanceCursor;

pub(super) fn prepare(
    prepared: MemoryBox<PreparedGenerationRootRemoval>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    scope: RootOriginBinding,
    (cursor, proof_digest): (&MaintenanceCursor, [u8; 32]),
    identities: (FileIdentity, FileIdentity),
    memory: &CleanupMemory,
) -> WorkResult {
    let evidence = CompletionEvidence {
        managed: identities.0,
        removed: identities.1,
        proof_digest,
        cursor,
    };

    root_action::build(prepared, metadata, &scope, evidence, memory).map(Some)
}
