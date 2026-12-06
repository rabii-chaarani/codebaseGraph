mod association;
mod staging;

use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::legacy::stream::header::identity::StreamIdentity,
    crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload,
};

pub(super) fn check(
    identity: &StreamIdentity,
    frame: FramePayload<'_>,
) -> Result<(), FixedControlError> {
    if frame.kind.is_association_checkpoint() {
        association::check(identity, frame.bytes)
    } else if frame.kind.is_seal() {
        staging::seal(identity, frame.bytes)
    } else if frame.kind.is_staging_checkpoint() {
        staging::checkpoint(identity, frame.bytes)
    } else {
        Ok(())
    }
}
