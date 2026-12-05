use super::LegacyStreamFrame;
use crate::storage::maintenance_legacy_stream::protocol::frame::geometry::{
    FRAME_FOOTER, FRAME_PREFIX,
};
use crate::storage::maintenance_legacy_stream::protocol::frame::view::payload::FramePayload;

impl LegacyStreamFrame {
    pub(in crate::storage::maintenance_legacy_stream) fn payload(&self) -> &[u8] {
        let wire = self.bytes.as_slice();
        &wire[FRAME_PREFIX..wire.len() - FRAME_FOOTER]
    }

    pub(in crate::storage::maintenance_legacy_stream) fn content(&self) -> FramePayload<'_> {
        FramePayload {
            kind: self.kind,
            bytes: self.payload(),
        }
    }
}
