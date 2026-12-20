use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::{
            budget::CleanupMemory,
            candidate::{prepare_generation_completion, PreparedGenerationCompletion},
        },
        lifecycle::admission::{PreparedPrivateMetadata, RootOriginBinding},
    },
};

use super::super::super::errors::{candidate::candidate_error, changed};
use super::CompletionEvidence;

pub(super) fn prepare(
    metadata: &PreparedPrivateMetadata,
    scope: &RootOriginBinding,
    evidence: CompletionEvidence<'_>,
    memory: &CleanupMemory,
) -> Result<PreparedGenerationCompletion, FixedControlError> {
    prepare_generation_completion(
        scope,
        metadata.committed().ok_or_else(changed)?,
        evidence.managed,
        evidence.removed,
        evidence.proof_digest,
        evidence.cursor,
        memory,
    )
    .map_err(candidate_error)
}
