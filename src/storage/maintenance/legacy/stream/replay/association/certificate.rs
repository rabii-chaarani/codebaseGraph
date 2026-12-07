use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::association::LegacyCacheCertificate;
use crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload;

pub(super) fn from_frame(
    frame: FramePayload<'_>,
) -> Result<Option<LegacyCacheCertificate>, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if frame.kind.is_cache_certificate() {
        let wire = frame.bytes.try_into().map_err(|_| invalid())?;
        return LegacyCacheCertificate::decode(wire)
            .map(Some)
            .map_err(|_| invalid());
    }
    if frame.kind.is_association_marker() {
        Ok(None)
    } else {
        Err(invalid())
    }
}
