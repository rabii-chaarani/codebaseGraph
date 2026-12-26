use crate::storage::{
    locks::FileIdentity,
    maintenance::{
        collection::budget::{CleanupMemory, MemoryBox},
        lifecycle::{
            admission::{PreparedPrivateMetadata, RootOriginBinding},
            generations::removal::PreparedGenerationRootRemoval,
        },
    },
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
