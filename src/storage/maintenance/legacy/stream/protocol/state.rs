use super::header::{
    extent::{StreamCheckpoint, StreamExtent},
    identity::StreamIdentity,
    intent::StreamIntent,
};

/// Stream identity and progress shared by readers and the mutation planner.
/// The idle maintenance cursor is only needed by the control record.
#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::legacy::stream) struct StreamState {
    pub(in crate::storage::maintenance::legacy::stream) identity: StreamIdentity,
    pub(in crate::storage::maintenance::legacy::stream) intent: StreamIntent,
    pub(in crate::storage::maintenance::legacy::stream) extent: StreamExtent,
    pub(in crate::storage::maintenance::legacy::stream) checkpoint: StreamCheckpoint,
}

pub(in crate::storage::maintenance::legacy::stream) fn start(
    identity: StreamIdentity,
) -> StreamState {
    StreamState {
        identity,
        intent: StreamIntent::start(),
        extent: StreamExtent::default(),
        checkpoint: StreamCheckpoint::default(),
    }
}
