mod prefix;

use super::super::super::CandidateError;
use super::super::slot::ArtifactSlot;
use crate::storage::maintenance::collection::journal::RetirementLeaf;

pub(in crate::storage::maintenance::collection::candidate::artifact) fn verify_reset(
    slot: &ArtifactSlot,
    leaf: &RetirementLeaf,
    cancel: &dyn Fn() -> bool,
) -> Result<u64, CandidateError> {
    let len = slot.metadata.stream_len();
    let end = leaf
        .stream_offset
        .checked_add(512)
        .ok_or(CandidateError::InvalidEvidence)?;
    if len != 0 && len != end {
        return Err(CandidateError::InvalidEvidence);
    }
    if len != 0 {
        prefix::verify(slot, leaf, len, cancel)?;
    }
    Ok(len)
}
