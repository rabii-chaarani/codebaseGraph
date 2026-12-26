mod seal;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::ReservedBytes;
use crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;

impl LegacyStreamReplay<'_> {
    pub(crate) fn checkpoint(&self) -> Result<ReservedBytes, FixedControlError> {
        if self.state.checkpoint.len == 0 {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        let frame = self.read_checkpoint()?;
        if !frame.kind.checkpoint()
            || frame.link().context != self.state.identity.context
            || frame.payload().len() as u64 != self.state.checkpoint.len
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        let mut bytes = self
            .memory
            .reserve(frame.payload().len())
            .map_err(FixedControlError::Resource)?
            .bytes(frame.payload().len())
            .map_err(FixedControlError::Resource)?;
        bytes.as_mut_slice().copy_from_slice(frame.payload());
        Ok(bytes)
    }

    fn read_checkpoint(&self) -> Result<LegacyStreamFrame, FixedControlError> {
        LegacyStreamFrame::read(
            self.metadata,
            self.state.checkpoint.offset,
            self.state.extent.committed.offset,
            self.memory,
        )
    }
}
