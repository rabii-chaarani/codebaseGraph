mod kinds;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_stream::protocol::header::kind::LegacyStreamKind;
use crate::storage::maintenance_legacy_stream::source::StreamSource;

/// Binds the stream kind and producer context to one physical source.
#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct StreamIdentity {
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyStreamKind,
    pub(in crate::storage::maintenance_legacy_stream) context: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) source: StreamSource,
}

pub(super) fn decode(
    kind: LegacyStreamKind,
    context: [u8; 32],
    source: &[u8; 512],
) -> Result<StreamIdentity, FixedControlError> {
    Ok(StreamIdentity {
        kind,
        source: StreamSource::decode(source)?,
        context,
    })
}

pub(in crate::storage::maintenance_legacy_stream) fn staging(
    source: LegacyClosedVersion,
) -> StreamIdentity {
    StreamIdentity {
        kind: LegacyStreamKind::Staging,
        source: StreamSource::Closed(source),
        context: source.context_digest(),
    }
}

pub(in crate::storage::maintenance_legacy_stream) fn association(
    source: StreamSource,
    context: [u8; 32],
) -> StreamIdentity {
    let kind = if source.is_closed() {
        LegacyStreamKind::Association
    } else {
        LegacyStreamKind::Backup
    };
    StreamIdentity {
        kind,
        context,
        source,
    }
}
