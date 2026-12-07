mod allocate;
mod wire;

use super::super::CandidateError;
use super::{locks, PreparedGenerationCompletion};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use crate::storage::maintenance::MaintenanceCursor;
pub(crate) fn prepare_generation_completion(
    scope: &RootOriginBinding,
    before: CommitFact,
    managed: locks::FileIdentity,
    removed: locks::FileIdentity,
    cohort_digest: [u8; 32],
    cursor: &MaintenanceCursor,
    memory: &CleanupMemory,
) -> Result<PreparedGenerationCompletion, CandidateError> {
    let _scratch = memory
        .reserve(wire::SIZE)
        .map_err(|_| CandidateError::ResourceLimit)?;

    let bytes = wire::encode(managed, removed, cohort_digest, cursor);
    let update = allocate::prepare_update(scope, before, &bytes, memory)?;
    allocate::completion(managed, removed, cohort_digest, update, memory)
}
