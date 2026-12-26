use super::{chain, LegacyStreamReplay};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;

impl LegacyStreamReplay<'_> {
    pub(super) fn scan_committed(
        &self,
        memory: &CleanupMemory,
        emit: &mut chain::FrameVisitor<'_>,
    ) -> Result<(), FixedControlError> {
        chain::scan(
            self.metadata,
            self.state.identity.context,
            self.state.extent.committed,
            memory,
            emit,
        )
    }
}
