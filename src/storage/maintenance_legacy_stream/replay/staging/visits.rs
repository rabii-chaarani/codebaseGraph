mod dispatch;
mod events;
mod rows;

use crate::storage::maintenance_legacy_staging::{StagingIssue, StagingReplayEvent};
use crate::storage::maintenance_legacy_stream::protocol::position::StreamPosition;
use crate::storage::maintenance_legacy_stream::replay::staging::LegacyStreamReplay;

pub(super) struct Visits<'a, 'source> {
    replay: &'a LegacyStreamReplay<'source>,
    start: StreamPosition,
    emit: &'a mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    pub(super) consumer_error: Option<StagingIssue>,
}
