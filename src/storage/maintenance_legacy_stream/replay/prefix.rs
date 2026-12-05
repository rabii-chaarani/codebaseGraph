use super::{chain, LegacyStreamReplay};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::protocol::frame::view::{
    link::FrameLink, payload::FramePayload,
};

impl LegacyStreamReplay<'_> {
    pub(super) fn scan_committed(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(u64, FrameLink, FramePayload<'_>) -> Result<(), FixedControlError>,
    ) -> Result<(), FixedControlError> {
        chain::scan(
            self.metadata,
            self.header.identity.context,
            self.header.extent.committed,
            memory,
            emit,
        )
    }
}
