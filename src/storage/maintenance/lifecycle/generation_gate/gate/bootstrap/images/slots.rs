use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::files::FreshGateFiles;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_DATA;
use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use {
    crate::storage::maintenance::lifecycle::controls::encode_slot,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(super) fn create(
    created: &mut FreshGateFiles<'_>,
    nonce: &[u8; 32],
) -> Result<([FileIdentity; 2], [u8; 32]), NativeError> {
    let mut slot = [0; SLOT_BYTES];
    let first = encode_slot(&mut slot, nonce, 0, &GateState::Idle.encode())
        .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?;
    let data0 = created.create(START_DATA[0], &slot)?;
    encode_slot(&mut slot, nonce, 0, b"")
        .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?;
    let data1 = created.create(START_DATA[1], &slot)?;
    Ok(([data0, data1], first.digest))
}
