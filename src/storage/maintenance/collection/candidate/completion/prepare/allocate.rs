use super::super::super::admission;
use super::{locks, CandidateError, CleanupMemory, PreparedGenerationCompletion};
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::{
    prepare_metadata_control, PreparedControlUpdate, RootOriginBinding,
};
use crate::storage::maintenance::lifecycle::controls::CommitFact;

pub(super) fn completion(
    managed: locks::FileIdentity,
    removed: locks::FileIdentity,
    cohort_digest: [u8; 32],
    update: PreparedControlUpdate,
    memory: &CleanupMemory,
) -> Result<PreparedGenerationCompletion, CandidateError> {
    Ok(PreparedGenerationCompletion {
        managed,
        removed,
        cohort_digest,
        update: MemoryBox::new(update, memory).map_err(|_| CandidateError::ResourceLimit)?,
    })
}

pub(super) fn prepare_update(
    scope: &RootOriginBinding,
    before: CommitFact,
    bytes: &[u8],
    memory: &CleanupMemory,
) -> Result<PreparedControlUpdate, CandidateError> {
    prepare_metadata_control(scope, before, bytes, memory).map_err(admission)
}
