use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
};

use super::super::super::super::errors::fixed_invalid;
use super::{decode, Frames, Selected};

pub(in crate::storage::maintenance::lifecycle::workspace_gate::transport::prepare) fn select<'a>(
    frames: &'a Frames,
    nonce: &[u8; 32],
) -> Result<Selected<'a>, FixedControlError> {
    let recovery = decode::inspect(frames, nonce);
    let (fact, slot) = match recovery {
        RecoveryStep::Committed(current) => (current, &frames.data[current.active]),
        RecoveryStep::RewriteIntendedSlot(intent) | RecoveryStep::CommitIntendedSlot(intent) => (
            CommitFact {
                generation: intent.after,
                active: intent.target,
                slot_digest: intent.slot_digest,
            },
            decode::intended_slot(frames),
        ),
        RecoveryStep::Unknown => return Err(fixed_invalid()),
    };
    Ok(Selected {
        fact,
        slot,
        recovery,
    })
}
