use super::GENERATION_PROOF_BYTES;
use crate::storage::maintenance_generation_gate::wire::fingerprint::digest;

pub(super) fn valid(proof: &[u8; GENERATION_PROOF_BYTES]) -> bool {
    let end = GENERATION_PROOF_BYTES - 32;
    &proof[..8] == b"CGGPR001"
        && proof[16..32]
            .iter()
            .chain(proof[2592..end].iter())
            .all(|&v| v == 0)
        && digest(&proof[..end]) == proof[end..]
}
