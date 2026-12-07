use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::encode_commit,
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::IntentFact,
    crate::storage::maintenance::lifecycle::controls::COMMIT_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use {
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::recovery::RemovalScratch,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::recovery::Selector,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::recovery::Slots,
};

pub(super) fn stage(
    prepared: &mut RemovalScratch,
    selector: &Selector,
    slots: &mut Slots,
    intent: IntentFact,
    rewrite: bool,
) -> Result<CommitFact, NativeError> {
    let start = COMMIT_BYTES + 96;
    let intended: &[u8; SLOT_BYTES] = selector.image[start..start + SLOT_BYTES]
        .try_into()
        .unwrap();
    if rewrite {
        prepared.push(1 + intent.target as u8, 0, intended)?;
    }
    slots.images[intent.target] = *intended;
    let next = CommitFact {
        generation: intent.after,
        active: intent.target,
        slot_digest: intent.slot_digest,
    };
    let mut bytes = [0; COMMIT_BYTES];
    encode_commit(&mut bytes, &prepared.binding.nonce, next)
        .map_err(|_| NativeError::InvalidInput("generation_gate_codec".into()))?;
    prepared.push(0, 0, &bytes)?;
    Ok(next)
}
