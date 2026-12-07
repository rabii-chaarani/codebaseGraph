use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::frame::view::link::FrameLink;
use crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition;

impl FrameLink {
    pub(in crate::storage::maintenance::legacy::stream) fn boundary_at(
        self,
        offset: u64,
    ) -> StreamPosition {
        StreamPosition {
            offset,
            sequence: self.sequence,
            digest: self.previous,
        }
    }
}

impl StreamPosition {
    pub(in crate::storage::maintenance::legacy::stream) fn verify(
        &self,
        context: [u8; 32],
        frame: FrameLink,
    ) -> Result<(), FixedControlError> {
        if (self.sequence, self.digest, context) != (frame.sequence, frame.previous, frame.context)
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(())
    }

    pub(in crate::storage::maintenance::legacy::stream) fn advance(
        &mut self,
        frame: FrameLink,
    ) -> Result<(), FixedControlError> {
        let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
        self.sequence = self.sequence.checked_add(1).ok_or_else(invalid)?;
        self.offset = self.offset.checked_add(frame.length).ok_or_else(invalid)?;
        self.digest = frame.digest;
        Ok(())
    }

    pub(in crate::storage::maintenance::legacy::stream) fn require_complete(
        &self,
        boundary: StreamPosition,
    ) -> Result<(), FixedControlError> {
        if *self != boundary {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(())
    }
}
