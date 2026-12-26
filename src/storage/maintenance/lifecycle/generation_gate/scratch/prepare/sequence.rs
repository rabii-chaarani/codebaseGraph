use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::decode_slot,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
};

use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::Slots;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

mod prepare;
pub(super) use prepare::prepare;

fn stage(
    prepared: &mut RemovalScratch,
    slots: &Slots,
    current: CommitFact,
) -> Result<(), NativeError> {
    prepared.recovery_end = prepared.count;
    let image = &slots.images[current.active];
    let slot = decode_slot(image, &prepared.binding.nonce)
        .map_err(|_| NativeError::InvalidInput("generation_gate_unknown_slot".into()))?;
    prepared.initial = GateState::decode(&image[56..56 + slot.payload_len])
        .ok_or_else(|| NativeError::InvalidInput("generation_gate_unknown_state".into()))?;
    if prepared.initial != GateState::Idle && prepared.initial != prepared.removing {
        return Err(NativeError::InvalidInput(
            "generation_other_removal_pending".into(),
        ));
    }
    let removing = prepared.removing;
    let closing = if prepared.initial == GateState::Idle {
        prepared.transition(current, removing)?
    } else {
        current
    };
    prepared.close_end = prepared.count;
    prepared.transition(closing, GateState::Idle)?;
    Ok(())
}
