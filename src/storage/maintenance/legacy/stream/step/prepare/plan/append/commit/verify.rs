use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::fingerprint::FrameFingerprint,
    crate::storage::maintenance::legacy::stream::protocol::frame::view::link::FrameLink,
    crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition,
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
