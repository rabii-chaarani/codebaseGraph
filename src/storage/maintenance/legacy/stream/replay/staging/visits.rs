mod dispatch;
mod events;
mod rows;

use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use {
    crate::storage::maintenance::legacy::staging::StagingIssue,
    crate::storage::maintenance::legacy::staging::StagingReplayEvent,
};

pub(super) struct Visits<'a, 'source> {
    metadata: &'source PreparedPrivateMetadata,
    memory: &'source CleanupMemory,
    context: [u8; 32],
    source_digest: [u8; 32],
    start: StreamPosition,
    emit: &'a mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    pub(super) consumer_error: Option<StagingIssue>,
}

impl<'a, 'source> Visits<'a, 'source> {
    pub(super) fn new(
        metadata: &'source PreparedPrivateMetadata,
        memory: &'source CleanupMemory,
        context: [u8; 32],
        source_digest: [u8; 32],
        emit: &'a mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    ) -> Self {
        Self {
            metadata,
            memory,
            context,
            source_digest,
            start: StreamPosition::default(),
            emit,
            consumer_error: None,
        }
    }
}
