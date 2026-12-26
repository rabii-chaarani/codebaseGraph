use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

use super::super::errors::generation::generation_error;
use super::super::work::metadata::prepare_work;
use super::context::Planner;
use super::result::WorkResult;
use super::root_action;

mod record;
mod reset;
mod witness;

impl Planner<'_> {
    pub(super) fn completed(&self, metadata: MemoryBox<PreparedPrivateMetadata>) -> WorkResult {
        let scope = metadata.origin_scope();
        let observed = witness::observe(&metadata, scope, self.memory)?;
        let prepared = root_action::observe(
            self.target,
            self.domain,
            &observed.proof,
            self.memory,
            self.cancel,
        )?;
        if prepared.observed_completed().map_err(generation_error)? {
            let control = reset::control(
                observed.record,
                observed.generation,
                observed.generation_len,
                &observed.proof,
            )?;
            return prepare_work(metadata, &control.encode(), None, false, self.memory).map(Some);
        }
        // Callback publication can precede the gate's final Idle transport.
        // Resume it against the same complete cohort after interruption.
        root_action::build(
            prepared,
            metadata,
            &scope,
            observed.record.evidence(),
            self.memory,
        )
        .map(Some)
    }
}
