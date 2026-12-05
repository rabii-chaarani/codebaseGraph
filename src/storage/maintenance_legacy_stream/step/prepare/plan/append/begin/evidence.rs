mod association;
mod staging;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::{
    header::identity::StreamIdentity,
    protocol::frame::{kind::LegacyFrameKind, view::payload::FramePayload},
};

pub(super) fn check(
    identity: &StreamIdentity,
    frame: FramePayload<'_>,
) -> Result<(), FixedControlError> {
    match frame.kind {
        LegacyFrameKind::AssociationCheckpoint => association::check(identity, frame.bytes),
        LegacyFrameKind::StagingSeal => staging::seal(identity, frame.bytes),
        LegacyFrameKind::StagingCheckpoint => staging::checkpoint(identity, frame.bytes),
        _ => Ok(()),
    }
}
