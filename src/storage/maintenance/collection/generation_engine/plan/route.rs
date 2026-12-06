use crate::storage::maintenance::collection::budget::MemoryBox;
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

use super::super::control::format::{role, PayloadRole};
use super::super::errors::changed;
use super::super::plan::result::WorkResult;
use super::super::state::GenerationPreparationState;
use super::context::Planner;

mod recovery;

impl Planner<'_> {
    pub(super) fn route(
        &self,
        state: &mut GenerationPreparationState,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        scope: RootOriginBinding,
    ) -> WorkResult {
        if let Some(recovery) = recovery::observe(&metadata, self.memory)? {
            return recovery::prepare(metadata, recovery, self.memory);
        }
        let payload = metadata.payload().ok_or_else(changed)?;
        match role(payload) {
            PayloadRole::Completed => self.completed(metadata),
            PayloadRole::Other => self.select(state, metadata, scope),
            PayloadRole::Open => self.retained(metadata, scope),
        }
    }
}
