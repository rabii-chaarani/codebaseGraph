mod full;

use super::super::{
    facts::WorkspaceOriginFacts, frame::encode, frame::image::FRAME_BYTES as FRAME,
};
use crate::error::NativeError;

pub(super) fn observe(
    bound: WorkspaceOriginFacts,
    suffix: &[u8],
    actual: Option<(u64, [u8; 32])>,
) -> Result<WorkspaceOriginFacts, NativeError> {
    if suffix.is_empty() {
        return Ok(bound);
    }
    if bound.directory || bound.control || bound.fifo {
        return Err(NativeError::InvalidInput(
            "workspace_directory_unexpected_completion".into(),
        ));
    }
    if suffix.len() == FRAME {
        return full::complete(bound, suffix, actual);
    }
    let (len, hash) = actual
        .ok_or_else(|| NativeError::InvalidInput("workspace_origin_unverified_partial".into()))?;
    if suffix != &encode(bound.completed(len, hash))[..suffix.len()] {
        return Err(NativeError::InvalidInput(
            "workspace_origin_unknown_partial".into(),
        ));
    }
    Ok(bound)
}
