use super::geometry::CURSOR_BYTES;
use crate::storage::maintenance::legacy::stream::protocol::state::StreamState;

/// Fixed observed stream facts. The admission step separately verifies custody.
#[derive(Clone, Copy)]
pub(crate) struct LegacyStreamHeader {
    pub(in crate::storage::maintenance::legacy::stream) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance::legacy::stream) state: StreamState,
}
