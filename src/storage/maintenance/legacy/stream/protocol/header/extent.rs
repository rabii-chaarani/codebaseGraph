use crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition;

#[derive(Clone, Copy, Default)]
pub(in crate::storage::maintenance::legacy::stream) struct StreamExtent {
    pub(in crate::storage::maintenance::legacy::stream) physical: StreamPosition,
    pub(in crate::storage::maintenance::legacy::stream) committed: StreamPosition,
}
#[derive(Clone, Copy, Default)]
pub(in crate::storage::maintenance::legacy::stream) struct StreamCheckpoint {
    pub(in crate::storage::maintenance::legacy::stream) offset: u64,
    pub(in crate::storage::maintenance::legacy::stream) len: u64,
    pub(in crate::storage::maintenance::legacy::stream) ack: [u8; 32],
}

impl StreamExtent {
    pub(in crate::storage::maintenance::legacy::stream) fn fully_committed(&self) -> bool {
        self.committed.offset == self.physical.offset
    }
}
