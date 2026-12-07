mod tail;

use super::{
    facts::{WorkspaceOriginFacts, WorkspaceOriginPhase},
    frame::decode,
    frame::image::FRAME_BYTES as FRAME,
};
use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::collection::budget::CleanupMemory;

/// Decode fixed facts. A partial Complete prefix requires the caller's actual
/// stable payload length and digest and still carries only creation facts.
pub(crate) fn decode_workspace_output_origin(
    bytes: &[u8],
    receipt: FileIdentity,
    actual: Option<(u64, [u8; 32])>,
    memory: &CleanupMemory,
) -> Result<WorkspaceOriginFacts, NativeError> {
    let _floor = memory
        .reserve(3 * std::mem::size_of::<WorkspaceOriginFacts>() + 2 * FRAME + 512)
        .map_err(|_| NativeError::InvalidInput("workspace_origin_memory_limit".into()))?;
    if !(FRAME..=2 * FRAME).contains(&bytes.len()) {
        return Err(NativeError::InvalidInput(
            "workspace_origin_unknown_size".into(),
        ));
    }
    let (first, suffix) = bytes.split_at(FRAME);
    let bound = decode(first.try_into().unwrap())
        .ok_or_else(|| NativeError::InvalidInput("workspace_origin_unknown_bound".into()))?;
    if bound.phase != WorkspaceOriginPhase::Bound || bound.receipt != receipt {
        return Err(NativeError::InvalidInput(
            "workspace_origin_binding_changed".into(),
        ));
    }
    tail::observe(bound, suffix, actual)
}
