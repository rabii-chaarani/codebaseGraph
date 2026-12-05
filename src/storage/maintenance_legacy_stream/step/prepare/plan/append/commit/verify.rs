use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::protocol::{
    frame::{kind::LegacyFrameKind, view::link::FrameLink},
    header::intent::StreamIntent,
    position::StreamPosition,
};

pub(super) fn verify(
    expected: &StreamIntent,
    position: StreamPosition,
    context: [u8; 32],
    link: FrameLink,
    kind: LegacyFrameKind,
) -> Result<(), FixedControlError> {
    position.verify(context, link)?;
    if !expected.pending()
        || expected.kind != kind
        || expected.digest != link.digest
        || expected.len != link.length
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
