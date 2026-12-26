use super::super::super::CandidateError;
use crate::storage::maintenance::collection::journal::RetirementLeaf;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

pub(super) fn decode(
    frame: &[u8; 512],
    scope: RootOriginBinding,
) -> Result<Option<RetirementLeaf>, CandidateError> {
    if frame.iter().all(|byte| *byte == 0) {
        return Ok(None);
    }
    let leaf = RetirementLeaf::decode(frame).map_err(|_| CandidateError::InvalidEvidence)?;
    if leaf.scope != scope {
        return Err(CandidateError::Stale);
    }
    Ok(Some(leaf))
}
