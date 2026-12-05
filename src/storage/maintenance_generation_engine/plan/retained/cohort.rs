use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_budget::MemoryBox;

use super::super::super::control::Control;
use super::super::super::plan::result::WorkResult;
use super::super::super::proof::{decode_bound_origin, read_proof};
use super::super::context::Planner;
use super::super::root_action::{self, CompletionEvidence};

impl Planner<'_> {
    #[inline(never)]
    pub(super) fn prepare_cohort(
        &self,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        scope: RootOriginBinding,
        mut control: Control,
    ) -> WorkResult {
        let proof = read_proof(&metadata, control.proof_digest, self.memory)?;
        let origin = decode_bound_origin(
            &proof,
            &control.generation,
            control.generation_len,
            control.source_epoch,
        )?;
        while control.selected < 12 && origin.leaves[usize::from(control.selected)].is_none() {
            control.selected += 1;
        }
        if control.selected == 12 {
            let evidence = CompletionEvidence {
                managed: origin.managed,
                removed: origin.directory,
                proof_digest: control.proof_digest,
                cursor: &control.cursor,
            };

            let prepared =
                root_action::observe(self.target, self.domain, &proof, self.memory, self.cancel)?;
            return root_action::build(prepared, metadata, &scope, evidence, self.memory).map(Some);
        }
        self.prepare_leaf(metadata, control, &proof, &origin)
    }
}
