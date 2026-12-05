use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};

use super::super::super::super::errors::changed;
use super::super::super::super::memory::boxed;

use crate::storage::maintenance_generation_gate::wire::{fingerprint::digest, seal::write::write};
use crate::storage::maintenance_generations::GENERATION_PROOF_BYTES;

/// Scoped admission can advance while an immutable bundle stays closed.
/// Recreate the committed source epoch before comparing its durable digest.
pub(super) fn restore_epoch(proof: &mut [u8; GENERATION_PROOF_BYTES], source_epoch: u64) {
    proof[8..16].copy_from_slice(&source_epoch.to_le_bytes());
    write(proof);
}

pub(super) fn prepare(
    image: [u8; GENERATION_PROOF_BYTES],
    source_epoch: u64,
    proof_digest: [u8; 32],
    stream_len: u64,
    memory: &CleanupMemory,
) -> Result<MemoryBox<[u8; GENERATION_PROOF_BYTES]>, FixedControlError> {
    let mut proof = boxed(image, memory)?;
    restore_epoch(&mut proof, source_epoch);
    if digest(&*proof) != proof_digest || stream_len > GENERATION_PROOF_BYTES as u64 {
        return Err(changed());
    }

    Ok(proof)
}
