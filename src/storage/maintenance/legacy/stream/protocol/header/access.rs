mod progress;

use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::stream::protocol::header::kind::LegacyStreamKind;
use {
    crate::storage::maintenance::legacy::stream::protocol::header::geometry::CURSOR_BYTES,
    crate::storage::maintenance::legacy::stream::protocol::header::record::LegacyStreamHeader,
};

impl LegacyStreamHeader {
    pub(crate) fn cursor(&self) -> &[u8; CURSOR_BYTES] {
        &self.cursor
    }
    pub(crate) fn source_version(&self) -> Option<LegacyClosedVersion> {
        self.state.identity.source.closed_version()
    }
    pub(crate) fn context_digest(&self) -> [u8; 32] {
        self.state.identity.context
    }
    pub(crate) fn committed_end(&self) -> u64 {
        self.state.extent.committed.offset
    }
    pub(crate) fn sequence(&self) -> u64 {
        self.state.extent.physical.sequence
    }
    pub(crate) fn chain_digest(&self) -> [u8; 32] {
        self.state.extent.physical.digest
    }
    pub(crate) fn kind(&self) -> LegacyStreamKind {
        self.state.identity.kind
    }
}
