use super::super::super::inspect::{validate_origin, OriginValidation};
use super::super::{ArtifactSlot, CandidateError, Probe};
use super::{CandidateLeaf, Handles};
use crate::storage::maintenance::lifecycle::origin::OriginFacts;

impl CandidateLeaf {
    pub(in crate::storage::maintenance::collection::candidate::artifact::select) fn inspect(
        &self,
        probe: &Probe<'_>,
        slot: &ArtifactSlot,
        handles: &Handles,
    ) -> Result<Option<(OriginFacts, [u8; 32])>, CandidateError> {
        let Ok(payload) = &handles.payload else {
            return Ok(None);
        };
        validate_origin(
            &slot.root,
            &handles.directory,
            payload,
            self.key,
            probe.memory,
            OriginValidation {
                incomplete: self.source_kind == 1,
                detached: false,
                cancel: probe.cancel,
            },
        )
    }
}
