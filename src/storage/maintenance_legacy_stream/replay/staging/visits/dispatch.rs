use super::{events, Visits};
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_staging::{StagingIssue, StagingReplayEvent};
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::view::{link::FrameLink, payload::FramePayload},
    protocol::position::StreamPosition,
};

impl<'a, 'source> Visits<'a, 'source> {
    pub(in crate::storage::maintenance_legacy_stream::replay::staging) fn new(
        replay: &'a LegacyStreamReplay<'source>,
        emit: &'a mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    ) -> Self {
        Self {
            replay,
            start: StreamPosition::default(),
            emit,
            consumer_error: None,
        }
    }

    pub(in crate::storage::maintenance_legacy_stream::replay::staging) fn accept(
        &mut self,
        offset: u64,
        link: FrameLink,
        frame: FramePayload<'_>,
    ) -> Result<(), FixedControlError> {
        if frame.kind.is_staging_payload() {
            events::replay(self, offset, link, frame.bytes)
        } else if frame.kind.is_staging_marker() {
            Ok(())
        } else {
            Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))
        }
    }
}
