mod seal;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_budget::ReservedBytes;
use crate::storage::maintenance_legacy_stream::protocol::frame::record::LegacyStreamFrame;
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;

impl LegacyStreamReplay<'_> {
    pub(crate) fn checkpoint(&self) -> Result<ReservedBytes, FixedControlError> {
        if self.header.checkpoint.len == 0 {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        let frame = LegacyStreamFrame::read(
            self.metadata,
            self.header.checkpoint.offset,
            self.header.extent.committed.offset,
            self.memory,
        )?;
        if !frame.kind.checkpoint()
            || frame.context != self.header.identity.context
            || frame.payload().len() as u64 != self.header.checkpoint.len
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
}
