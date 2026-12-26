use super::super::super::control::Control;
use super::super::super::{
    admission, CandidateError, CleanupMemory, MemoryBox, PreparedAppend, Work,
};

pub(in crate::storage::maintenance::collection::candidate::artifact) fn metadata_work(
    prepared: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    control: &Control,
    memory: &CleanupMemory,
    append: Option<[u8; 512]>,
) -> Result<Work, CandidateError> {
    let before = prepared
        .committed()
        .ok_or(CandidateError::InvalidEvidence)?;
    let update = crate::storage::maintenance::lifecycle::admission::prepare_metadata_control(
        &prepared.origin_scope(),
        before,
        &control.encode(),
        memory,
    )
    .map_err(admission)?;
    let update = MemoryBox::new(update, memory).map_err(|_| CandidateError::ResourceLimit)?;
    Ok(Work::Metadata {
        prepared,
        update,
        append: append.map(|frame| PreparedAppend {
            offset: u64::from_le_bytes(frame[32..40].try_into().unwrap()),
            frame,
        }),
        reset: None,
    })
}
pub(in crate::storage::maintenance::collection::candidate::artifact) fn next_stage(
    leaf: &mut crate::storage::maintenance::collection::journal::RetirementLeaf,
    stage: crate::storage::maintenance::collection::journal::RetirementStage,
) -> Result<(), CandidateError> {
    leaf.stage_generation = leaf
        .stage_generation
        .checked_add(1)
        .ok_or(CandidateError::InvalidEvidence)?;
    leaf.stage = stage;
    Ok(())
}
