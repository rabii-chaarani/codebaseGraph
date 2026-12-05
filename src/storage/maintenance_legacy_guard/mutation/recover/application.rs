mod finish;

use super::super::super::super::locks::{FixedControlError, FixedControlProblem};
use super::super::super::super::maintenance_budget::MutationGrant;
use super::super::super::super::maintenance_controls::{recovery_step, RecoveryStep};
use super::super::super::slots::Images;
use super::super::durable;
use std::fs::File;

pub(super) fn apply(
    state: &File,
    images: &Images,
    nonce: [u8; 32],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let facts = images.decode(&nonce);
    let step = recovery_step(facts.commit, facts.intent, facts.slots);
    let rewrite = matches!(step, RecoveryStep::RewriteIntendedSlot(_));
    match step {
        RecoveryStep::RewriteIntendedSlot(intent) | RecoveryStep::CommitIntendedSlot(intent) => {
            finish::finish(state, images, nonce, intent, rewrite, grant)?
        }
        RecoveryStep::Committed(_) => {}
        RecoveryStep::Unknown => {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ))
        }
    }
    if facts.intent.is_some() {
        durable::clear_intent(state, grant)?;
    }
    Ok(())
}
