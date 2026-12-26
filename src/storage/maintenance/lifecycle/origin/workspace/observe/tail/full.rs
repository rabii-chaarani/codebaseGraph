use super::super::super::{facts::WorkspaceOriginFacts, frame::decode};
use crate::error::NativeError;

pub(super) fn complete(
    bound: WorkspaceOriginFacts,
    suffix: &[u8],
    actual: Option<(u64, [u8; 32])>,
) -> Result<WorkspaceOriginFacts, NativeError> {
    let facts = decode(suffix.try_into().unwrap())
        .ok_or_else(|| NativeError::InvalidInput("workspace_origin_unknown_completion".into()))?;
    if facts != bound.completed(facts.byte_len, facts.payload_sha256) {
        return Err(NativeError::InvalidInput(
            "workspace_origin_operation_changed".into(),
        ));
    }
    let actual = actual
        .ok_or_else(|| NativeError::InvalidInput("workspace_origin_integrity_required".into()))?;
    if actual != (facts.byte_len, facts.payload_sha256) {
        return Err(NativeError::InvalidInput(
            "workspace_origin_payload_changed".into(),
        ));
    }
    Ok(facts)
}
