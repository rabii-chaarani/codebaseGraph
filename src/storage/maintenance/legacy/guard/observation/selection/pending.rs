mod payload;

use super::super::super::slots::{Facts, Images};
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};
use {
    crate::storage::maintenance::lifecycle::controls::CommitFact,
    crate::storage::maintenance::lifecycle::controls::RecoveryStep,
};

pub(super) fn previous(
    images: &Images,
    facts: &Facts,
    step: RecoveryStep,
    nonce: &[u8; 32],
) -> Result<CommitFact, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let intent = match step {
        RecoveryStep::Committed(_) => facts.intent.ok_or_else(invalid)?,
        RecoveryStep::RewriteIntendedSlot(intent) | RecoveryStep::CommitIntendedSlot(intent) => {
            payload::validate(images, intent, nonce)?;
            intent
        }
        RecoveryStep::Unknown => return Err(FixedControlError::Invalid(FixedControlProblem::Busy)),
    };
    let active = 1 - intent.target;
    let slot = facts.slots[active].ok_or_else(invalid)?;
    if slot.generation != intent.before {
        return Err(invalid());
    }
    Ok(CommitFact {
        generation: intent.before,
        active,
        slot_digest: slot.digest,
    })
}
