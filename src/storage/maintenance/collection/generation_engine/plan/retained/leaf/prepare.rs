use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;

use super::super::super::super::control::Control;
use super::super::super::super::control::DETACHED;
use super::super::super::context::Planner;
use super::super::super::result::WorkResult;
use super::{
    disposition,
    presence::{self, SourceGeneration},
};

impl Planner<'_> {
    #[inline(never)]
    pub(in crate::storage::maintenance::collection::generation_engine::plan::retained) fn prepare_leaf(
        &self,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        control: Control,
        proof: &[u8; GENERATION_PROOF_BYTES],
        origin: &SourceGeneration,
    ) -> WorkResult {
        let tombstone = control.tombstone();

        let site = presence::observe(self.target, origin.managed, &tombstone, self.memory)?;
        let detached = site.detached;
        if control.stage == DETACHED && !detached {
            let _source = presence::verify_unlinked(&site.managed, origin, control.selected)?;
            return disposition::after_unlink(metadata, control, self.memory).map(Some);
        }
        let prepared = self.prepare_leaf_evidence(
            usize::from(control.selected),
            proof,
            detached.then_some(tombstone),
        )?;
        disposition::prepare(
            metadata,
            control,
            prepared,
            tombstone,
            detached,
            self.memory,
        )
        .map(Some)
    }
}
