use super::Observed;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::replay::LegacyStreamReplay;

impl Observed {
    pub(in crate::storage::maintenance_legacy_stream::association) fn replay<'a>(
        &'a self,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Result<LegacyStreamReplay<'a>, FixedControlError> {
        LegacyStreamReplay::for_source(&self.metadata, self.source, context, memory)
    }
}
