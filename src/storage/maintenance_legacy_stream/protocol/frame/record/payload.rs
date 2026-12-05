use crate::storage::maintenance_legacy_stream::protocol::frame::geometry::{
    FRAME_FOOTER, FRAME_PREFIX,
};
use crate::storage::maintenance_legacy_stream::protocol::frame::record::LegacyStreamFrame;
use crate::storage::maintenance_legacy_stream::protocol::frame::view::{
    link::FrameLink, payload::FramePayload,
};

impl LegacyStreamFrame {
    pub(in crate::storage::maintenance_legacy_stream) fn payload(&self) -> &[u8] {
        let wire = self.bytes.as_slice();
        &wire[FRAME_PREFIX..wire.len() - FRAME_FOOTER]
    }

    pub(in crate::storage::maintenance_legacy_stream) fn link(&self) -> FrameLink {
        FrameLink {
            sequence: self.sequence,
            context: self.context,
            previous: self.previous,
            digest: self.digest,
            length: self.bytes.as_slice().len() as u64,
        }
    }

    pub(in crate::storage::maintenance_legacy_stream) fn content(&self) -> FramePayload<'_> {
        FramePayload {
            kind: self.kind,
            bytes: self.payload(),
        }
    }
}
