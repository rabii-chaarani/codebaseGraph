use super::Observed;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

impl Observed {
    pub(in crate::storage::maintenance::legacy::stream::association::prepare) fn replay_checkpoint(
        &self,
        memory: &CleanupMemory,
    ) -> Result<Option<ReservedBytes>, FixedControlError> {
        let Some(state) = self.state.as_ref() else {
            return Ok(None);
        };
        let replay = self.replay(state.identity.context, memory)?;
        Ok(replay.checkpoint().ok())
    }

    pub(in crate::storage::maintenance::legacy::stream::association) fn replay<'a>(
        &'a self,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Result<LegacyStreamReplay<'a>, FixedControlError> {
        LegacyStreamReplay::with_source_digest(
            &self.metadata,
            || self.source.digest(),
            context,
            !self.source.is_closed(),
            memory,
        )
    }
}
