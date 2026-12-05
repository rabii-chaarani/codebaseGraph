mod progress;

use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_stream::protocol::header::{
    geometry::CURSOR_BYTES, record::LegacyStreamHeader,
};
use crate::storage::maintenance_legacy_stream::{
    protocol::header::kind::LegacyStreamKind, source::StreamSource,
};

impl LegacyStreamHeader {
    pub(crate) fn cursor(&self) -> &[u8; CURSOR_BYTES] {
        &self.cursor
    }
    pub(crate) fn source_version(&self) -> Option<LegacyClosedVersion> {
        match self.identity.source {
            StreamSource::Closed(s) => Some(s),
            StreamSource::Active(_) => None,
        }
    }
    pub(crate) fn context_digest(&self) -> [u8; 32] {
        self.identity.context
    }
    pub(crate) fn committed_end(&self) -> u64 {
        self.extent.committed.offset
    }
    pub(crate) fn sequence(&self) -> u64 {
        self.extent.physical.sequence
    }
    pub(crate) fn chain_digest(&self) -> [u8; 32] {
        self.extent.physical.digest
    }
    pub(crate) fn kind(&self) -> LegacyStreamKind {
        self.identity.kind
    }
}
