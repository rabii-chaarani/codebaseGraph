mod payload;

use super::super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::super::maintenance_controls::{CommitFact, RecoveryStep};
use super::super::super::slots::{Facts, Images};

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
