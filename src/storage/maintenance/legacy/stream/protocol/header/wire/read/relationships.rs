mod pending;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::geometry::FRAME_LIMIT,
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamCheckpoint,
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamExtent,
    crate::storage::maintenance::legacy::stream::protocol::header::intent::StreamIntent,
};

pub(super) fn check(
    extent: StreamExtent,
    checkpoint: StreamCheckpoint,
    intent: StreamIntent,
) -> Result<(), FixedControlError> {
    if extent.committed.offset > extent.physical.offset
        || extent.committed.sequence > extent.physical.sequence
        || intent.frame.len > FRAME_LIMIT as u64
        || checkpoint.offset > extent.committed.offset
        || !pending::valid(intent.pending(), intent.frame, checkpoint.len)
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
