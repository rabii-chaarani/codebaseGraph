use crate::storage::locks::FileIdentity;
use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

use super::super::super::context::Planner;
use super::super::super::result::WorkResult;
use super::super::super::root_action::{self, CompletionEvidence};
use crate::storage::maintenance::MaintenanceCursor;

pub(super) fn prepare(
    planner: &Planner<'_>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    scope: RootOriginBinding,
    (cursor, proof_digest): (&MaintenanceCursor, [u8; 32]),
    proof: &[u8; GENERATION_PROOF_BYTES],
    identities: (FileIdentity, FileIdentity),
) -> WorkResult {
    let evidence = CompletionEvidence {
        managed: identities.0,
        removed: identities.1,
        proof_digest,
        cursor,
    };

    let prepared = root_action::observe(
        planner.target,
        planner.domain,
        proof,
        planner.memory,
        planner.cancel,
    )?;
    root_action::build(prepared, metadata, &scope, evidence, planner.memory).map(Some)
}
