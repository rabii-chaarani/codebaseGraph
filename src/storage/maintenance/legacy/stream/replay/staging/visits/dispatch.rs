use super::{events, Visits};
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::view::link::FrameLink,
    crate::storage::maintenance::legacy::stream::protocol::frame::view::payload::FramePayload,
};

impl Visits<'_, '_> {
    pub(in crate::storage::maintenance::legacy::stream::replay::staging) fn accept(
        &mut self,
        offset: u64,
        link: FrameLink,
        frame: FramePayload<'_>,
    ) -> Result<(), FixedControlError> {
        if frame.kind.is_staging_payload() {
            self.start = events::replay(self, link.boundary_at(offset), frame.bytes)?;
            self.start.advance(link)
        } else if frame.kind.is_staging_marker() {
            Ok(())
        } else {
            Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))
        }
    }
}
