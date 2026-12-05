use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::ReservedBytes;
use crate::storage::maintenance_legacy_stream::protocol::frame::{
    geometry::FRAME_FOOTER, geometry::FRAME_PREFIX, kind::LegacyFrameKind,
    record::LegacyStreamFrame,
};
use crate::storage::maintenance_legacy_stream::{
    protocol::wire::checksum::checked, protocol::wire::integer::num,
};

pub(super) fn read(
    bytes: ReservedBytes,
    prefix: &[u8; FRAME_PREFIX],
) -> Result<LegacyStreamFrame, FixedControlError> {
    let wire = bytes.as_slice();
    if !checked(wire) || &wire[..FRAME_PREFIX] != prefix {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    let digest_start = wire.len() - FRAME_FOOTER;
    let kind = LegacyFrameKind::parse(wire[8])?;
    kind.validate(&wire[FRAME_PREFIX..digest_start])?;
    Ok(LegacyStreamFrame {
        kind,
        sequence: num(&wire[48..]),
        context: wire[16..48].try_into().unwrap(),
        previous: wire[64..96].try_into().unwrap(),
        digest: wire[digest_start..].try_into().unwrap(),
        bytes,
    })
}
