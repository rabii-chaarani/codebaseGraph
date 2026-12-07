use super::{CandidateError, RetirementLeaf};
use crate::storage::maintenance::collection::journal::RetirementStage;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

pub(super) fn verify(
    bytes: &[u8; 512],
    scope: RootOriginBinding,
    offset: u64,
) -> Result<(), CandidateError> {
    let record = RetirementLeaf::decode(bytes).map_err(|_| CandidateError::InvalidEvidence)?;
    if record.scope != scope
        || record.stream_offset != offset
        || record.stage != RetirementStage::AppendIntent
        || record.stage_generation != 0
    {
        return Err(CandidateError::InvalidEvidence);
    }
    Ok(())
}
