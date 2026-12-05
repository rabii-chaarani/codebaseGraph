use super::header::{
    extent::{StreamCheckpoint, StreamExtent},
    identity::StreamIdentity,
    intent::StreamIntent,
};

/// Stream identity and progress shared by readers and the mutation planner.
/// The idle maintenance cursor is only needed by the control record.
#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamState {
    pub(in crate::storage::maintenance_legacy_stream) identity: StreamIdentity,
    pub(in crate::storage::maintenance_legacy_stream) intent: StreamIntent,
    pub(in crate::storage::maintenance_legacy_stream) extent: StreamExtent,
    pub(in crate::storage::maintenance_legacy_stream) checkpoint: StreamCheckpoint,
}

pub(in crate::storage::maintenance_legacy_stream) fn start(
    identity: StreamIdentity,
) -> StreamState {
    StreamState {
        identity,
        intent: StreamIntent::start(),
        extent: StreamExtent::default(),
        checkpoint: StreamCheckpoint::default(),
    }
}
