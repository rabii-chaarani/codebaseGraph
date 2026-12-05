use super::LegacyStreamAction;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::{geometry::CURSOR_BYTES, identity::StreamIdentity, kind::LegacyStreamKind},
    source::StreamSource,
};

pub(in crate::storage::maintenance_legacy_stream::step) struct InitialStream {
    pub(in crate::storage::maintenance_legacy_stream::step) cursor: [u8; CURSOR_BYTES],
    pub(in crate::storage::maintenance_legacy_stream::step) identity: StreamIdentity,
}

impl LegacyStreamAction {
    pub(in crate::storage::maintenance_legacy_stream::step) fn initial(
        &self,
    ) -> Option<InitialStream> {
        let (cursor, source, context, kind) = match self {
            Self::Start {
                cursor,
                source,
                context,
                kind,
            } => (*cursor, StreamSource::Closed(*source), *context, *kind),
            Self::StartActive {
                cursor,
                source,
                context,
            } => (
                *cursor,
                StreamSource::Active(*source),
                *context,
                LegacyStreamKind::Backup,
            ),
            _ => return None,
        };
        let identity = StreamIdentity {
            kind,
            source,
            context,
        };
        Some(InitialStream { cursor, identity })
    }
}
