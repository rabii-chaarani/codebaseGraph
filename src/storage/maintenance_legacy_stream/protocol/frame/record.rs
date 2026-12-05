mod payload;

use crate::storage::maintenance_budget::ReservedBytes;
use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;
use crate::storage::maintenance_legacy_stream::protocol::frame::view::link::FrameLink;

pub(crate) struct LegacyStreamFrame {
    pub(in crate::storage::maintenance_legacy_stream) bytes: ReservedBytes,
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyFrameKind,
    pub(super) link: FrameLink,
}

impl LegacyStreamFrame {
    pub(in crate::storage::maintenance_legacy_stream) fn link(&self) -> FrameLink {
        self.link
    }
}
