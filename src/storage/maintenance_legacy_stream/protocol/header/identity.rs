use crate::storage::maintenance_legacy_stream::protocol::header::kind::LegacyStreamKind;
use crate::storage::maintenance_legacy_stream::source::StreamSource;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamIdentity {
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyStreamKind,
    pub(in crate::storage::maintenance_legacy_stream) context: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) source: StreamSource,
}

mod kinds;
