use super::super::super::super::CandidateError;
use super::super::super::super::{admission, CleanupMemory, MemoryBox};
use super::super::Role;
use crate::storage::maintenance::lifecycle::admission::{
    prepare_metadata_recovery, PreparedControlUpdate, PreparedPrivateMetadata,
};

impl Role<'_> {
    pub(in crate::storage::maintenance::collection::candidate::preparation::role) fn recovery(
        &self,
        metadata: &PreparedPrivateMetadata,
    ) -> Result<Option<PreparedControlUpdate>, CandidateError> {
        prepare_metadata_recovery(metadata, self.request.memory).map_err(admission)
    }
}

pub(in crate::storage::maintenance::collection::candidate::preparation::role) fn box_update(
    update: PreparedControlUpdate,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedControlUpdate>, CandidateError> {
    MemoryBox::new(update, memory).map_err(|_| CandidateError::ResourceLimit)
}
