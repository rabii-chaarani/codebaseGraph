use super::{ArtifactSlot, CandidateError, CandidateLeaf, OriginFacts, Probe};
use crate::storage::maintenance::collection::journal::{RetirementLeaf, RetirementStage};

pub(super) fn intent(
    probe: &Probe<'_>,
    slot: &ArtifactSlot,
    leaf: CandidateLeaf,
    origin: OriginFacts,
    receipt_digest: [u8; 32],
) -> Result<RetirementLeaf, CandidateError> {
    let mut operation = [0; 32];
    getrandom::fill(&mut operation).map_err(|_| CandidateError::InvalidEvidence)?;
    Ok(RetirementLeaf {
        stage: RetirementStage::AppendIntent,
        source_epoch: probe.expected.counter(),
        stage_generation: 0,
        stream_offset: slot.metadata.stream_len(),
        key: leaf.key,
        directory: origin.directory,
        payload: origin.payload,
        receipt: origin.receipt,
        scope: slot.metadata.origin_scope(),
        operation,
        byte_len: origin.byte_len,
        digest: origin.payload_sha256,
        directory_created: origin.directory_created,
        receipt_digest,
        source_kind: leaf.source_kind,
        source_name: leaf.source_name,
    })
}
