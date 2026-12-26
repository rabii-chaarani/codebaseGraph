mod payload;

use crate::storage::maintenance::collection::budget::ReservedBytes;
use crate::storage::maintenance::legacy::stream::protocol::frame::kind::LegacyFrameKind;
use crate::storage::maintenance::legacy::stream::protocol::frame::view::link::FrameLink;

pub(crate) struct LegacyStreamFrame {
    pub(in crate::storage::maintenance::legacy::stream) bytes: ReservedBytes,
    pub(in crate::storage::maintenance::legacy::stream) kind: LegacyFrameKind,
    pub(super) link: FrameLink,
}

impl LegacyStreamFrame {
    pub(in crate::storage::maintenance::legacy::stream) fn link(&self) -> FrameLink {
        self.link
    }
}
