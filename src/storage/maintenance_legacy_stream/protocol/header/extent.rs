use crate::storage::maintenance_legacy_stream::protocol::position::StreamPosition;

#[derive(Clone, Copy, Default)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamExtent {
    pub(in crate::storage::maintenance_legacy_stream) physical: StreamPosition,
    pub(in crate::storage::maintenance_legacy_stream) committed: StreamPosition,
}
#[derive(Clone, Copy, Default)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamCheckpoint {
    pub(in crate::storage::maintenance_legacy_stream) offset: u64,
    pub(in crate::storage::maintenance_legacy_stream) len: u64,
    pub(in crate::storage::maintenance_legacy_stream) ack: [u8; 32],
}

impl StreamExtent {
    pub(in crate::storage::maintenance_legacy_stream) fn fully_committed(&self) -> bool {
        self.committed.offset == self.physical.offset
    }
}
