use super::{
    extent::{StreamCheckpoint, StreamExtent},
    geometry::CURSOR_BYTES,
    identity::StreamIdentity,
    intent::StreamIntent,
};

/// Fixed observed stream facts. The admission step separately verifies custody.
#[derive(Clone, Copy)]
pub(crate) struct LegacyStreamHeader {
    pub(in crate::storage::maintenance_legacy_stream) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance_legacy_stream) identity: StreamIdentity,
    pub(in crate::storage::maintenance_legacy_stream) intent: StreamIntent,
    pub(in crate::storage::maintenance_legacy_stream) extent: StreamExtent,
    pub(in crate::storage::maintenance_legacy_stream) checkpoint: StreamCheckpoint,
}
