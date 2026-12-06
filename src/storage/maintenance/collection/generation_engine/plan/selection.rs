use crate::storage::maintenance::collection::budget::MemoryBox;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

use super::super::plan::result::WorkResult;
use super::super::state::GenerationPreparationState;
use super::context::Planner;

mod discover;
mod idle;
mod intent;

impl Planner<'_> {
    #[inline(never)]
    pub(super) fn select(
        &self,
        state: &mut GenerationPreparationState,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        scope: RootOriginBinding,
    ) -> WorkResult {
        let Some(cursor) = idle::cursor(&metadata, scope)? else {
            return Ok(None);
        };
        let Some((address, observed)) =
            discover::pick(self.target, self.memory, self.cancel, &cursor, state)?
        else {
            return Ok(None);
        };
        let len = intent::generation_len(&address);
        let prepared = self.prepare_exact(&address.0[..len])?;
        intent::prepare(
            metadata,
            cursor,
            address,
            observed,
            &prepared,
            self.expected.counter(),
            self.memory,
        )
        .map(Some)
    }
}
