use crate::{
    error::NativeError,
    storage::maintenance::lifecycle::controls::{
        decode_slot, CommitFact, IntentFact, COMMIT_BYTES, SELECTOR_BYTES, SLOT_BYTES,
    },
};

use crate::storage::maintenance::lifecycle::generation_gate::gate::view::select::{
    payload, GateState,
};

/// A complete intent closes its named generation even if the target slot or
/// commit still needs recovery. Startup only observes this state.
pub(super) fn read(
    image: &[u8; SELECTOR_BYTES],
    nonce: &[u8; 32],
    intent: IntentFact,
) -> Result<(CommitFact, GateState), NativeError> {
    let intended = &image[COMMIT_BYTES + 96..COMMIT_BYTES + 96 + SLOT_BYTES];
    let fact = decode_slot(intended, nonce)
        .map_err(|_| NativeError::InvalidInput("generation_gate_unknown_intent".into()))?;
    let state = payload(intended, fact.payload_len)?;
    Ok((
        CommitFact {
            generation: intent.after,
            active: intent.target,
            slot_digest: intent.slot_digest,
        },
        state,
    ))
}
