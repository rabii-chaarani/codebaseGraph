use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::lifecycle::generations::error::GenerationError;
use crate::storage::maintenance::lifecycle::generations::leaf::model::PreparedGeneration;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

mod inner;
use inner::{input::Request, load::prepare};

/// Resume only from the complete cohort prefix already authenticated by the
/// caller's admitted private stream. This consumes no native SDK or SQL and
/// never reconstructs origin from the remaining file names after DB removal.
pub(crate) fn prepare_generation_resume(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    proof: &[u8; GENERATION_PROOF_BYTES],
    selected: usize,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGeneration>, GenerationError> {
    let request = Request {
        proof,
        selected,
        detached: None,
        cancel,
    };
    Ok(prepare(target, domain, request, memory)?)
}
// Keep source selection, immutable closure proof and the shared memory account explicit in this role adapter.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_generation_detached(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    proof: &[u8; GENERATION_PROOF_BYTES],
    selected: usize,
    tombstone: [u8; 73],
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<MemoryBox<PreparedGeneration>, GenerationError> {
    if &tombstone[..9] != b".retired-"
        || !tombstone[9..]
            .iter()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
    {
        return Err(GenerationError::Unknown);
    }
    let request = Request {
        proof,
        selected,
        detached: Some(tombstone),
        cancel,
    };
    Ok(prepare(target, domain, request, memory)?)
}
