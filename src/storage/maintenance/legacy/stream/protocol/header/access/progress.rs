use crate::storage::maintenance::legacy::stream::protocol::frame::kind::LegacyFrameKind;
use crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader;

impl LegacyStreamHeader {
    pub(crate) fn awaits_checkpoint(&self) -> bool {
        self.state.intent.awaiting()
    }
    pub(crate) fn done(&self) -> bool {
        self.state.intent.done()
    }
    pub(crate) fn resetting(&self) -> bool {
        self.state.intent.resetting()
    }
    pub(crate) fn pending_kind(&self) -> Option<LegacyFrameKind> {
        self.state.intent.pending_frame().map(|frame| frame.kind)
    }
    pub(crate) fn pending(&self) -> bool {
        self.state.intent.pending()
    }
}
