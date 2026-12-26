use crate::storage::locks::{
    encode_coordination_incarnation, FixedControlError, FixedControlProblem as Problem,
    COORDINATION_HEADER_BYTES,
};
use crate::storage::maintenance::legacy::bootstrap::existing_coordination_nonce;
use crate::storage::maintenance::legacy::guard::invalid;
use std::path::PathBuf;

pub(super) struct Nonces {
    pub(super) gate: [u8; 32],
    pub(super) owner: [u8; 32],
    pub(super) job: [u8; 32],
}

pub(super) fn fresh() -> Result<Nonces, FixedControlError> {
    let mut nonces = Nonces {
        gate: [0; 32],
        owner: [0; 32],
        job: [0; 32],
    };
    for bytes in [&mut nonces.gate, &mut nonces.owner, &mut nonces.job] {
        getrandom::fill(bytes).map_err(|_| invalid(Problem::InvalidRecord))?;
    }
    Ok(nonces)
}

pub(super) fn refresh(nonces: &mut Nonces, paths: &[PathBuf; 3]) -> Result<(), FixedControlError> {
    nonces.gate = existing_coordination_nonce(&paths[0])?.unwrap_or(nonces.gate);
    nonces.owner = existing_coordination_nonce(&paths[2])?.unwrap_or(nonces.owner);
    Ok(())
}

pub(super) fn headers(nonces: &Nonces) -> [[u8; COORDINATION_HEADER_BYTES]; 3] {
    [
        encode_coordination_incarnation(nonces.gate),
        encode_coordination_incarnation(nonces.owner),
        encode_coordination_incarnation(nonces.job),
    ]
}
