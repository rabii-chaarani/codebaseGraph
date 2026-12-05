use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::protocol::{
    frame::{fingerprint::FrameFingerprint, view::link::FrameLink},
    position::StreamPosition,
};

pub(super) fn verify(
    expected: Option<FrameFingerprint>,
    position: StreamPosition,
    context: [u8; 32],
    link: FrameLink,
    actual: FrameFingerprint,
) -> Result<(), FixedControlError> {
    position.verify(context, link)?;
    if expected != Some(actual) {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
