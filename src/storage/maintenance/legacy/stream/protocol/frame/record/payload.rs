use super::LegacyStreamFrame;
use crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::geometry::FRAME_FOOTER,
    crate::storage::maintenance::legacy::stream::protocol::frame::geometry::FRAME_PREFIX,
};

impl LegacyStreamFrame {
    pub(in crate::storage::maintenance::legacy::stream) fn payload(&self) -> &[u8] {
        let wire = self.bytes.as_slice();
        &wire[FRAME_PREFIX..wire.len() - FRAME_FOOTER]
    }

    pub(in crate::storage::maintenance::legacy::stream) fn content(&self) -> FramePayload<'_> {
        FramePayload {
            kind: self.kind,
            bytes: self.payload(),
        }
    }
}
