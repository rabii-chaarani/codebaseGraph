use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::MemoryBox;

use super::super::super::control::{Control, PROOF_INTENT, RESET_INTENT};
use super::super::context::Planner;
use super::super::result::WorkResult;
use super::{proof_intent, reset};

impl Planner<'_> {
    #[inline(never)]
    pub(in crate::storage::maintenance_generation_engine::plan) fn retained(
        &self,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        scope: RootOriginBinding,
    ) -> WorkResult {
        let control = Control::read(&metadata, scope)?;
        if control.stage == RESET_INTENT {
            return reset::prepare(metadata, &control.cursor, control.proof_digest, self.memory)
                .map(Some);
        }
        if control.stage == PROOF_INTENT {
            let prepared =
                self.prepare_exact(&control.generation[..usize::from(control.generation_len)])?;
            return proof_intent::prepare(metadata, control, &prepared, self.memory).map(Some);
        }
        self.prepare_cohort(metadata, scope, control)
    }
}
