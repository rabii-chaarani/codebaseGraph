use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::{
    protocol::{
        frame::kind::LegacyFrameKind,
        header::{
            identity::StreamIdentity, intent::StreamIntent, kind::LegacyStreamKind, phase::Phase,
        },
        wire::integer::num,
    },
    source::StreamSource,
};

pub(super) fn read(bytes: &[u8]) -> Result<(StreamIdentity, StreamIntent), FixedControlError> {
    let kind = LegacyStreamKind::decode(bytes[8])?;
    let phase = Phase::decode(bytes[9])?;
    let source = StreamSource::decode(bytes[1128..1640].try_into().unwrap())?;
    let identity = StreamIdentity {
        kind,
        source,
        context: bytes[1640..1672].try_into().unwrap(),
    };
    let intent = StreamIntent {
        phase,
        kind: LegacyFrameKind::parse(bytes[1784])?,
        len: num(&bytes[1792..]),
        digest: bytes[1800..1832].try_into().unwrap(),
    };
    Ok((identity, intent))
}
