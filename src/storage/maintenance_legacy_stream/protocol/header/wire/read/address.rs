use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::protocol::{
    frame::fingerprint,
    header::{
        identity::{self, StreamIdentity},
        intent::StreamIntent,
        kind::LegacyStreamKind,
        phase::Phase,
    },
    wire::integer::num,
};

pub(super) fn read(bytes: &[u8]) -> Result<(StreamIdentity, StreamIntent), FixedControlError> {
    let kind = LegacyStreamKind::decode(bytes[8])?;
    let phase = Phase::decode(bytes[9])?;
    let identity = identity::decode(
        kind,
        bytes[1640..1672].try_into().unwrap(),
        bytes[1128..1640].try_into().unwrap(),
    )?;
    let intent = StreamIntent {
        phase,
        frame: fingerprint::decode(
            bytes[1784],
            num(&bytes[1792..]),
            bytes[1800..1832].try_into().unwrap(),
        )?,
    };
    Ok((identity, intent))
}
