use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;
use crate::storage::maintenance_legacy_stream::protocol::header::record::LegacyStreamHeader;

impl LegacyStreamHeader {
    pub(crate) fn awaits_checkpoint(&self) -> bool {
        self.intent.awaiting()
    }
    pub(crate) fn done(&self) -> bool {
        self.intent.done()
    }
    pub(crate) fn resetting(&self) -> bool {
        self.intent.resetting()
    }
    pub(crate) fn pending_kind(&self) -> Option<LegacyFrameKind> {
        if self.pending() {
            Some(self.intent.kind)
        } else {
            None
        }
    }
    pub(crate) fn pending(&self) -> bool {
        self.intent.pending()
    }
}
