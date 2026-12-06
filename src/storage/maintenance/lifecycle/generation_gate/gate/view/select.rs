use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::decode_slot,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use crate::storage::maintenance::lifecycle::generation_gate::gate::view::GateState;

pub(in crate::storage::maintenance::lifecycle::generation_gate) mod facts;
mod intended;

pub(super) fn committed(
    image: &[u8; SELECTOR_BYTES],
    data: &[[u8; SLOT_BYTES]; 2],
    nonce: &[u8; 32],
) -> Result<(CommitFact, GateState), NativeError> {
    let slots = data.each_ref().map(|slot| decode_slot(slot, nonce).ok());
    match facts::observe(image, slots, nonce) {
        RecoveryStep::Committed(commit) => {
            let fact = slots[commit.active]
                .ok_or_else(|| NativeError::InvalidInput("generation_gate_unknown_slot".into()))?;
            Ok((commit, payload(&data[commit.active], fact.payload_len)?))
        }
        RecoveryStep::RewriteIntendedSlot(intent) | RecoveryStep::CommitIntendedSlot(intent) => {
            intended::read(image, nonce, intent)
        }
        RecoveryStep::Unknown => Err(NativeError::InvalidInput(
            "generation_gate_recovery_unknown".into(),
        )),
    }
}

fn payload(slot: &[u8], len: usize) -> Result<GateState, NativeError> {
    GateState::decode(&slot[56..56 + len])
        .ok_or_else(|| NativeError::InvalidInput("generation_gate_unknown_state".into()))
}
