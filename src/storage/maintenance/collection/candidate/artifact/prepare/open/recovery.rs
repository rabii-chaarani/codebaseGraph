use super::super::super::super::{admission, CleanupMemory, MemoryBox};
use super::{CandidateError, Work};
use crate::storage::maintenance::lifecycle::admission::{
    prepare_metadata_recovery, PreparedControlUpdate, PreparedPrivateMetadata,
};

pub(super) fn prepare(
    metadata: &PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<PreparedControlUpdate>, CandidateError> {
    prepare_metadata_recovery(metadata, memory).map_err(admission)
}

pub(super) fn package(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    update: PreparedControlUpdate,
    memory: &CleanupMemory,
) -> Result<Work, CandidateError> {
    Ok(Work::Metadata {
        prepared: metadata,
        update: MemoryBox::new(update, memory).map_err(|_| CandidateError::ResourceLimit)?,
        append: None,
        reset: None,
    })
}
